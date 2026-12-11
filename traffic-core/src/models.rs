//! Data models for Traffic Core

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;
use validator::Validate;
use std::collections::HashMap;

// ==================== Station Models ====================

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Station {
    pub id: Uuid,
    pub external_id: String,
    pub name: String,
    pub location_lat: f64,
    pub location_lng: f64,
    pub road_type: Option<String>,
    pub lane_count: Option<i32>,
    pub speed_limit: Option<i32>,
    pub sensor_type: Option<String>,
    pub metadata: serde_json::Value,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateStationRequest {
    #[validate(length(min = 1, max = 100))]
    pub external_id: String,
    
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    
    #[validate(range(min = -90.0, max = 90.0))]
    pub location_lat: f64,
    
    #[validate(range(min = -180.0, max = 180.0))]
    pub location_lng: f64,
    
    #[validate(length(max = 50))]
    pub road_type: Option<String>,
    
    #[validate(range(min = 1, max = 20))]
    pub lane_count: Option<i32>,
    
    #[validate(range(min = 10, max = 150))]
    pub speed_limit: Option<i32>,
    
    #[validate(length(max = 50))]
    pub sensor_type: Option<String>,
    
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateStationRequest {
    #[validate(length(min = 1, max = 255))]
    pub name: Option<String>,
    
    #[validate(range(min = -90.0, max = 90.0))]
    pub location_lat: Option<f64>,
    
    #[validate(range(min = -180.0, max = 180.0))]
    pub location_lng: Option<f64>,
    
    #[validate(length(max = 50))]
    pub road_type: Option<String>,
    
    #[validate(range(min = 1, max = 20))]
    pub lane_count: Option<i32>,
    
    #[validate(range(min = 10, max = 150))]
    pub speed_limit: Option<i32>,
    
    #[validate(length(max = 50))]
    pub sensor_type: Option<String>,
    
    pub metadata: Option<serde_json::Value>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StationListResponse {
    pub stations: Vec<Station>,
    pub total: i64,
    pub page: u32,
    pub page_size: u32,
}

// ==================== Traffic Observation Models ====================

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct TrafficObservation {
    pub time: DateTime<Utc>,
    pub station_id: Uuid,
    pub vehicle_count: i32,
    pub avg_speed_kmh: Option<f64>,
    pub occupancy_percent: Option<f64>,
    pub vehicle_types: serde_json::Value,
    pub weather_data: serde_json::Value,
    pub quality_score: f64,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct IngestObservationRequest {
    #[validate(range(min = 0))]
    pub vehicle_count: i32,
    
    #[validate(range(min = 0.0, max = 200.0))]
    pub avg_speed_kmh: Option<f64>,
    
    #[validate(range(min = 0.0, max = 100.0))]
    pub occupancy_percent: Option<f64>,
    
    pub vehicle_types: Option<HashMap<String, i32>>,
    pub weather_data: Option<HashMap<String, serde_json::Value>>,
    
    #[validate(range(min = 0.0, max = 1.0))]
    pub quality_score: Option<f64>,
    
    #[validate(length(max = 50))]
    pub source: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct IngestBatchRequest {
    pub station_id: Uuid,
    #[validate(length(min = 1, max = 10000))]
    pub observations: Vec<IngestObservationWithTime>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct IngestObservationWithTime {
    pub time: DateTime<Utc>,
    #[validate]
    pub data: IngestObservationRequest,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IngestResponse {
    pub inserted: usize,
    pub failed: usize,
    pub errors: Vec<String>,
}

// ==================== Aggregated Data Models ====================

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct HourlyAggregated {
    pub bucket: DateTime<Utc>,
    pub station_id: Uuid,
    pub observation_count: i64,
    pub total_vehicles: i64,
    pub avg_vehicles_per_obs: f64,
    pub avg_speed_kmh: Option<f64>,
    pub max_speed_kmh: Option<f64>,
    pub min_speed_kmh: Option<f64>,
    pub avg_occupancy: Option<f64>,
    pub max_occupancy: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct DailyAggregated {
    pub bucket: DateTime<Utc>,
    pub station_id: Uuid,
    pub observation_count: i64,
    pub total_vehicles: i64,
    pub avg_vehicles_per_obs: f64,
    pub avg_speed_kmh: Option<f64>,
    pub max_speed_kmh: Option<f64>,
    pub min_speed_kmh: Option<f64>,
    pub avg_occupancy: Option<f64>,
}

// ==================== Forecast Models ====================

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Forecast {
    pub id: Uuid,
    pub request_id: Option<Uuid>,
    pub station_id: Uuid,
    pub model_name: String,
    pub model_version: String,
    pub forecast_horizon_minutes: i32,
    pub input_window_minutes: i32,
    pub predictions: serde_json::Value,
    pub metrics: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateForecastRequest {
    pub station_id: Uuid,
    
    #[validate(length(min = 1, max = 100))]
    pub model_name: Option<String>,
    
    #[validate(range(min = 5, max = 1440))]
    pub forecast_horizon_minutes: i32,
    
    /// How much history before the latest observation to train on.
    #[validate(range(min = 10, max = 129600))]
    pub input_window_minutes: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForecastPrediction {
    pub time: DateTime<Utc>,
    pub vehicle_count: f64,
    pub confidence_lower: Option<f64>,
    pub confidence_upper: Option<f64>,
    pub avg_speed_kmh: Option<f64>,
    pub occupancy_percent: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForecastResponse {
    pub id: Uuid,
    pub station_id: Uuid,
    pub station_name: Option<String>,
    pub model_name: String,
    pub model_version: String,
    pub forecast_horizon_minutes: i32,
    pub input_window_minutes: i32,
    pub predictions: Vec<ForecastPrediction>,
    pub metrics: ForecastMetrics,
    /// Comparison of the models on held-out data; absent on forecasts saved by older versions.
    #[serde(default)]
    pub evaluation: Option<crate::ml::ForecastEvaluation>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ForecastMetrics {
    pub mae: Option<f64>,
    pub rmse: Option<f64>,
    pub mape: Option<f64>,
    pub smape: Option<f64>,
    pub training_samples: Option<i64>,
    pub last_trained_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForecastListResponse {
    pub forecasts: Vec<ForecastSummary>,
    pub total: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ForecastSummary {
    pub id: Uuid,
    pub station_id: Uuid,
    pub model_name: String,
    pub model_version: String,
    pub forecast_horizon_minutes: i32,
    pub created_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
}

// ==================== Model Models ====================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub name: String,
    pub version: String,
    pub description: String,
    pub model_type: ModelType,
    pub supported_horizons: Vec<i32>,
    pub min_input_window: i32,
    pub max_input_window: i32,
    pub requires_gpu: bool,
    pub metrics: Option<ModelMetrics>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelType {
    Arima,
    Sarima,
    SeasonalNaive,
    MovingAverage,
    ExponentialSmoothing,
    Prophet,
    Lstm,
    Transformer,
    LinearRegression,
    RandomForest,
    GradientBoosting,
    Ensemble,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ModelMetrics {
    pub model_name: String,
    pub model_version: String,
    pub station_id: Option<Uuid>,
    pub evaluation_period_start: DateTime<Utc>,
    pub evaluation_period_end: DateTime<Utc>,
    pub mae: Option<f64>,
    pub rmse: Option<f64>,
    pub mape: Option<f64>,
    pub smape: Option<f64>,
    pub sample_count: Option<i64>,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

// ==================== Gateway Sync Models ====================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatewayStationSync {
    pub stations: Vec<GatewayStation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatewayStation {
    pub id: Uuid,
    pub external_id: String,
    pub name: String,
    pub location_lat: f64,
    pub location_lng: f64,
    pub road_type: Option<String>,
    pub lane_count: Option<i32>,
    pub speed_limit: Option<i32>,
    #[serde(default, deserialize_with = "deserialize_sensor_type", skip_serializing_if = "Option::is_none")]
    pub sensor_type: Option<Option<String>>,
    pub is_active: bool,
}

fn deserialize_sensor_type<'de, D>(deserializer: D) -> Result<Option<Option<String>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Option::<String>::deserialize(deserializer).map(Some)
}

#[cfg(test)]
mod tests {
    use super::GatewayStation;
    use serde_json::json;

    #[test]
    fn station_sync_distinguishes_missing_sensor_type_from_clear() {
        let mut payload = json!({
            "id": "d743066a-7d5c-408c-950c-da76f2eac78c",
            "external_id": "station-1",
            "name": "Station 1",
            "location_lat": 50.45,
            "location_lng": 30.52,
            "is_active": true,
        });

        let legacy: GatewayStation = serde_json::from_value(payload.clone()).unwrap();
        assert_eq!(legacy.sensor_type, None);
        assert!(serde_json::to_value(legacy).unwrap().get("sensor_type").is_none());

        payload["sensor_type"] = json!(null);
        let cleared: GatewayStation = serde_json::from_value(payload.clone()).unwrap();
        assert_eq!(cleared.sensor_type, Some(None));

        payload["sensor_type"] = json!("radar");
        let updated: GatewayStation = serde_json::from_value(payload).unwrap();
        assert_eq!(updated.sensor_type, Some(Some("radar".into())));
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatewayForecastRequest {
    pub request_id: Uuid,
    pub station_id: Uuid,
    pub forecast_horizon_minutes: i32,
    pub model_name: Option<String>,
    pub priority: ForecastPriority,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ForecastPriority {
    Low,
    Normal,
    High,
    Urgent,
}

// ==================== Health & Info Models ====================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
    pub uptime_seconds: u64,
    pub database: ComponentHealth,
    pub redis: ComponentHealth,
    pub ml_models: ComponentHealth,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentHealth {
    pub status: String,
    pub latency_ms: Option<u64>,
    pub details: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerInfoResponse {
    pub name: String,
    pub version: String,
    pub rust_version: String,
    pub build_timestamp: String,
    pub git_commit: Option<String>,
    pub features: Vec<String>,
    pub config: ServerInfoConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerInfoConfig {
    pub max_forecast_horizon_minutes: i32,
    pub max_input_window_minutes: i32,
    pub supported_models: Vec<String>,
    pub default_model: String,
}
