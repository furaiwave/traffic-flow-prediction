//! Error types for Traffic Core

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    
    #[error("Configuration error: {0}")]
    Config(#[from] config::ConfigError),
    
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    
    #[error("Validation error: {0}")]
    Validation(String),
    
    #[error("Not found: {resource} with id {id}")]
    NotFound { resource: String, id: Uuid },
    
    #[error("Station not found: {0}")]
    StationNotFound(Uuid),
    
    #[error("Forecast not found: {0}")]
    ForecastNotFound(Uuid),
    
    #[error("Model not found: {0}")]
    ModelNotFound(String),
    
    #[error("Insufficient data for forecasting: need at least {required} observations, got {available}")]
    InsufficientData { required: usize, available: usize },
    
    #[error("ML inference error: {0}")]
    MlInference(String),
    
    #[error("Model training error: {0}")]
    ModelTraining(String),
    
    #[error("External service error: {service} - {message}")]
    ExternalService { service: String, message: String },
    
    #[error("Rate limit exceeded")]
    RateLimited,
    
    #[error("Internal server error: {0}")]
    Internal(String),
    
    #[error("Bad request: {0}")]
    BadRequest(String),
    
    #[error("Conflict: {0}")]
    Conflict(String),
    
    #[error("Service unavailable: {0}")]
    ServiceUnavailable(String),
    
    #[error("Timeout: {0}")]
    Timeout(String),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("UUID error: {0}")]
    Uuid(#[from] uuid::Error),
    
    #[error("Chrono error: {0}")]
    Chrono(#[from] chrono::ParseError),
    
    #[error("Migration error: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),
    
    #[error("Anyhow error: {0}")]
    Anyhow(#[from] anyhow::Error),
}

impl From<validator::ValidationErrors> for AppError {
    fn from(errors: validator::ValidationErrors) -> Self {
        Self::Validation(errors.to_string())
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_code, message): (_, _, std::borrow::Cow<str>) = match &self {
            AppError::Database(e) => {
                tracing::error!("Database error: {}", e);
                (StatusCode::INTERNAL_SERVER_ERROR, "DATABASE_ERROR", "Internal database error".into())
            }
            AppError::Config(e) => {
                tracing::error!("Config error: {}", e);
                (StatusCode::INTERNAL_SERVER_ERROR, "CONFIG_ERROR", "Configuration error".into())
            }
            AppError::Serialization(e) => {
                tracing::error!("Serialization error: {}", e);
                (StatusCode::INTERNAL_SERVER_ERROR, "SERIALIZATION_ERROR", "Data serialization error".into())
            }
            AppError::Validation(msg) => (StatusCode::BAD_REQUEST, "VALIDATION_ERROR", msg.as_str().into()),
            AppError::NotFound { resource, id } => (
                StatusCode::NOT_FOUND,
                "NOT_FOUND",
                format!("{} with id {} not found", resource, id).into()
            ),
            AppError::StationNotFound(id) => (
                StatusCode::NOT_FOUND,
                "STATION_NOT_FOUND",
                format!("Station with id {} not found", id).into()
            ),
            AppError::ForecastNotFound(id) => (
                StatusCode::NOT_FOUND,
                "FORECAST_NOT_FOUND",
                format!("Forecast with id {} not found", id).into()
            ),
            AppError::ModelNotFound(name) => (
                StatusCode::NOT_FOUND,
                "MODEL_NOT_FOUND",
                format!("Model '{}' not found", name).into()
            ),
            AppError::InsufficientData { required, available } => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "INSUFFICIENT_DATA",
                format!("Need at least {} observations, got {}", required, available).into()
            ),
            AppError::MlInference(msg) => {
                tracing::error!("ML inference error: {}", msg);
                (StatusCode::INTERNAL_SERVER_ERROR, "ML_INFERENCE_ERROR", "Model inference failed".into())
            }
            AppError::ModelTraining(msg) => {
                tracing::error!("Model training error: {}", msg);
                (StatusCode::INTERNAL_SERVER_ERROR, "MODEL_TRAINING_ERROR", "Model training failed".into())
            }
            AppError::ExternalService { service, message } => {
                tracing::error!("External service error ({}): {}", service, message);
                (StatusCode::BAD_GATEWAY, "EXTERNAL_SERVICE_ERROR", "External service unavailable".into())
            }
            AppError::RateLimited => (StatusCode::TOO_MANY_REQUESTS, "RATE_LIMITED", "Rate limit exceeded".into()),
            AppError::Internal(msg) => {
                tracing::error!("Internal error: {}", msg);
                (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR", "Internal server error".into())
            }
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, "BAD_REQUEST", msg.as_str().into()),
            AppError::Conflict(msg) => (StatusCode::CONFLICT, "CONFLICT", msg.as_str().into()),
            AppError::ServiceUnavailable(msg) => (StatusCode::SERVICE_UNAVAILABLE, "SERVICE_UNAVAILABLE", msg.as_str().into()),
            AppError::Timeout(msg) => (StatusCode::REQUEST_TIMEOUT, "TIMEOUT", msg.as_str().into()),
            AppError::Io(e) => {
                tracing::error!("IO error: {}", e);
                (StatusCode::INTERNAL_SERVER_ERROR, "IO_ERROR", "I/O error".into())
            }
            AppError::Uuid(e) => (StatusCode::BAD_REQUEST, "INVALID_UUID", e.to_string().into()),
            AppError::Chrono(e) => (StatusCode::BAD_REQUEST, "INVALID_DATE", e.to_string().into()),
            AppError::Migration(e) => {
                tracing::error!("Migration error: {}", e);
                (StatusCode::INTERNAL_SERVER_ERROR, "MIGRATION_ERROR", "Database migration failed".into())
            }
            AppError::Anyhow(e) => {
                tracing::error!("Error: {}", e);
                (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR", "Internal server error".into())
            }
        };
        
        let body = Json(json!({
            "error": {
                "code": error_code,
                "message": message,
                "details": self.to_string()
            }
        }));
        
        (status, body).into_response()
    }
}

pub type Result<T> = std::result::Result<T, AppError>;