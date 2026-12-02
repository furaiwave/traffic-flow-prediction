//! Station management endpoints

use axum::{
    extract::{State, Path, Query},
    response::Json,
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;
use crate::AppState;
use crate::models::*;
use crate::error::Result;

#[derive(Debug, Deserialize)]
pub struct StationQuery {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub active_only: Option<bool>,
}

/// GET /api/v1/stations
pub async fn list_stations(
    State(state): State<AppState>,
    Query(query): Query<StationQuery>,
) -> Result<Json<StationListResponse>> {
    let page = query.page.unwrap_or(0);
    let page_size = query.page_size.unwrap_or(20).min(100);
    let active_only = query.active_only.unwrap_or(true);
    
    let response = state.station_service.list(page, page_size, active_only).await?;
    Ok(Json(response))
}

/// GET /api/v1/stations/:id
pub async fn get_station(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Station>> {
    let station = state.station_service.get_by_id(id).await?;
    Ok(Json(station))
}

/// POST /api/v1/stations
pub async fn create_station(
    State(state): State<AppState>,
    Json(req): Json<CreateStationRequest>,
) -> Result<(StatusCode, Json<Station>)> {
    req.validate()?;
    let station = state.station_service.create(req).await?;
    Ok((StatusCode::CREATED, Json(station)))
}

/// PUT /api/v1/stations/:id
pub async fn update_station(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateStationRequest>,
) -> Result<Json<Station>> {
    req.validate()?;
    let station = state.station_service.update(id, req).await?;
    Ok(Json(station))
}

/// DELETE /api/v1/stations/:id
pub async fn delete_station(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    state.station_service.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// POST /internal/stations/sync - Sync stations from gateway
pub async fn sync_from_gateway(
    State(state): State<AppState>,
    Json(req): Json<GatewayStationSync>,
) -> Result<Json<SyncResponse>> {
    let count = state.station_service.sync_from_gateway(req.stations).await?;
    Ok(Json(SyncResponse { synced: count }))
}

#[derive(Debug, Serialize)]
pub struct SyncResponse {
    pub synced: usize,
}