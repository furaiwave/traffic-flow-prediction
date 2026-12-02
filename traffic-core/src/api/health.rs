//! Health check and server info endpoints

use axum::{
    extract::State,
    response::Json,
};
use crate::AppState;
use crate::models::{HealthResponse, ComponentHealth, ServerInfoResponse, ServerInfoConfig};

static START_TIME: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

fn get_uptime() -> u64 {
    START_TIME.get_or_init(std::time::Instant::now).elapsed().as_secs()
}

/// GET /api/v1/health
pub async fn health_check(State(state): State<AppState>) -> Json<HealthResponse> {
    let db_healthy = state.db.health_check().await.is_ok();
    
    let response = HealthResponse {
        status: if db_healthy { "healthy" } else { "degraded" }.to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        uptime_seconds: get_uptime(),
        database: ComponentHealth {
            status: if db_healthy { "healthy" } else { "unhealthy" }.to_string(),
            latency_ms: None,
            details: None,
        },
        redis: ComponentHealth {
            status: "unknown".to_string(),
            latency_ms: None,
            details: None,
        },
        ml_models: ComponentHealth {
            status: "healthy".to_string(),
            latency_ms: None,
            details: Some(serde_json::json!({
                "loaded_models": state.forecast_service.available_models().len()
            })),
        },
    };
    
    Json(response)
}

/// GET /api/v1/info
pub async fn server_info(State(state): State<AppState>) -> Json<ServerInfoResponse> {
    let models: Vec<String> = state.forecast_service.available_models().into_iter().map(|model| model.name).collect();
    
    Json(ServerInfoResponse {
        name: "Traffic Core".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        rust_version: option_env!("RUSTC_VERSION").unwrap_or("unknown").to_string(),
        build_timestamp: option_env!("BUILD_TIMESTAMP").unwrap_or("unknown").to_string(),
        git_commit: option_env!("GIT_COMMIT").map(|s| s.to_string()),
        features: vec![
            "arima".to_string(),
            "linear_regression".to_string(),
            "moving_average".to_string(),
            "exponential_smoothing".to_string(),
            "random_forest".to_string(),
        ],
        config: ServerInfoConfig {
            max_forecast_horizon_minutes: 1440,
            max_input_window_minutes: 10080,
            supported_models: models,
            default_model: state.config.ml.default_model.clone(),
        },
    })
}