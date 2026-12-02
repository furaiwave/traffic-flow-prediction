//! Traffic data ingestion and retrieval endpoints

use axum::{
    extract::{State, Path, Query},
    response::Json,
    http::StatusCode,
};
use serde::Deserialize;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use validator::Validate;
use crate::AppState;
use crate::models::*;
use crate::error::Result;

#[derive(Debug, Deserialize)]
pub struct DataQuery {
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub limit: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct AggregatedQuery {
    pub from: DateTime<Utc>,
    pub to: DateTime<Utc>,
}

/// POST /api/v1/data/ingest
pub async fn ingest_batch(
    State(state): State<AppState>,
    Json(req): Json<IngestBatchRequest>,
) -> Result<(StatusCode, Json<IngestResponse>)> {
    req.validate()?;
    let response = state.traffic_service.ingest_batch(req.station_id, req.observations).await?;
    Ok((StatusCode::CREATED, Json(response)))
}

/// GET /api/v1/data/station/:station_id
pub async fn get_station_data(
    State(state): State<AppState>,
    Path(station_id): Path<Uuid>,
    Query(query): Query<DataQuery>,
) -> Result<Json<Vec<TrafficObservation>>> {
    let to = query.to.unwrap_or_else(Utc::now);
    let from = query.from.unwrap_or_else(|| to - chrono::Duration::hours(24));
    let limit = query.limit.map(|l| l.min(10000).max(1));
    
    let data = state.traffic_service.get_station_data(station_id, from, to, limit).await?;
    Ok(Json(data))
}

/// GET /api/v1/data/station/:station_id/latest
pub async fn get_latest(
    State(state): State<AppState>,
    Path(station_id): Path<Uuid>,
    Query(query): Query<LatestQuery>,
) -> Result<Json<Vec<TrafficObservation>>> {
    let count = query.count.unwrap_or(100).min(1000).max(1);
    let data = state.traffic_service.get_latest(station_id, count).await?;
    Ok(Json(data))
}

#[derive(Debug, Deserialize)]
pub struct LatestQuery {
    pub count: Option<i64>,
}

/// GET /api/v1/data/aggregated/hourly
pub async fn get_hourly_aggregated(
    State(_state): State<AppState>,
    Query(_query): Query<AggregatedQuery>,
) -> Result<Json<Vec<HourlyAggregated>>> {
    // In a real implementation, you'd get station_id from the query
    // For now, return empty - would need station_id parameter
    Ok(Json(vec![]))
}

/// GET /api/v1/data/aggregated/daily
pub async fn get_daily_aggregated(
    State(_state): State<AppState>,
    Query(_query): Query<AggregatedQuery>,
) -> Result<Json<Vec<DailyAggregated>>> {
    // Same as above - needs station_id
    Ok(Json(vec![]))
}

/// GET /api/v1/data/station/:station_id/aggregated/hourly
pub async fn get_station_hourly_aggregated(
    State(state): State<AppState>,
    Path(station_id): Path<Uuid>,
    Query(query): Query<AggregatedQuery>,
) -> Result<Json<Vec<HourlyAggregated>>> {
    let data = state.traffic_service.get_hourly_aggregated(station_id, query.from, query.to).await?;
    Ok(Json(data))
}

/// GET /api/v1/data/station/:station_id/aggregated/daily
pub async fn get_station_daily_aggregated(
    State(state): State<AppState>,
    Path(station_id): Path<Uuid>,
    Query(query): Query<AggregatedQuery>,
) -> Result<Json<Vec<DailyAggregated>>> {
    let data = state.traffic_service.get_daily_aggregated(station_id, query.from, query.to).await?;
    Ok(Json(data))
}