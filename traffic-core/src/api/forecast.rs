//! Forecasting endpoints

use axum::{
    extract::{State, Path, Query},
    response::Json,
    http::StatusCode,
};
use serde::Deserialize;
use uuid::Uuid;
use validator::Validate;
use crate::AppState;
use crate::models::*;
use crate::error::{AppError, Result};

#[derive(Debug, Deserialize)]
pub struct ForecastListQuery {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

/// POST /api/v1/forecast
pub async fn create_forecast(
    State(state): State<AppState>,
    Json(req): Json<CreateForecastRequest>,
) -> Result<(StatusCode, Json<ForecastResponse>)> {
    req.validate()?;
    
    // Validate horizon
    if req.forecast_horizon_minutes > 1440 {
        return Err(AppError::BadRequest("Forecast horizon cannot exceed 1440 minutes (24 hours)".into()));
    }
    
    if let Some(window) = req.input_window_minutes {
        if window > 10080 {
            return Err(AppError::BadRequest("Input window cannot exceed 10080 minutes (7 days)".into()));
        }
    }
    
    let response = state.forecast_service.create_forecast(req).await?;
    Ok((StatusCode::CREATED, Json(response)))
}

/// GET /api/v1/forecast/:id
pub async fn get_forecast(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ForecastResponse>> {
    let forecast = state.forecast_service.get_forecast(id).await?;
    Ok(Json(forecast))
}

/// GET /api/v1/forecast/station/:station_id
pub async fn list_forecasts(
    State(state): State<AppState>,
    Path(station_id): Path<Uuid>,
    Query(query): Query<ForecastListQuery>,
) -> Result<Json<ForecastListResponse>> {
    let page = query.page.unwrap_or(0);
    let page_size = query.page_size.unwrap_or(20).min(100);
    
    let response = state.forecast_service.list_forecasts(station_id, page, page_size).await?;
    Ok(Json(response))
}

/// GET /api/v1/forecast/models
pub async fn list_models(
    State(state): State<AppState>,
) -> Result<Json<Vec<ModelInfo>>> {
    let models = state.forecast_service.list_models().await?;
    Ok(Json(models))
}

/// GET /api/v1/forecast/models/:name/metrics
pub async fn get_model_metrics(
    State(state): State<AppState>,
    Path(name): Path<String>,
    Query(query): Query<ModelMetricsQuery>,
) -> Result<Json<Vec<ModelMetrics>>> {
    let metrics = state.forecast_service.get_model_metrics(&name, &query.version, query.station_id).await?;
    Ok(Json(metrics))
}

#[derive(Debug, Deserialize)]
pub struct ModelMetricsQuery {
    pub version: String,
    pub station_id: Option<Uuid>,
}

/// POST /internal/forecast/request - Process forecast request from gateway
pub async fn process_forecast_request(
    State(state): State<AppState>,
    Json(req): Json<GatewayForecastRequest>,
) -> Result<Json<ForecastResponse>> {
    let response = state.forecast_service.process_gateway_request(req).await?;
    Ok(Json(response))
}