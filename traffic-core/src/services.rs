//! Business logic services

use std::sync::Arc;
use chrono::{DateTime, Utc, Duration as ChronoDuration};
use uuid::Uuid;
use validator::Validate;
use tracing::info;
use crate::config::Config;
use crate::db::{DatabasePool, StationRepository, TrafficRepository, ForecastRepository, StationRepo, TrafficRepo, ForecastRepo};
use crate::models::*;
use crate::error::{AppError, Result};
use crate::ml::{MlEngine, ForecastInput};

/// Station management service
pub struct StationService {
    repo: StationRepo,
}

impl StationService {
    pub fn new(pool: DatabasePool) -> Self {
        Self { repo: StationRepo::new(pool) }
    }
    
    pub async fn create(&self, req: CreateStationRequest) -> Result<Station> {
        req.validate()?;
        
        // Check if external_id already exists
        if self.repo.get_by_external_id(&req.external_id).await?.is_some() {
            return Err(AppError::Conflict(format!("Station with external_id '{}' already exists", req.external_id)));
        }
        
        self.repo.create(&req).await
    }
    
    pub async fn get_by_id(&self, id: Uuid) -> Result<Station> {
        self.repo.get_by_id(id).await?
            .ok_or_else(|| AppError::StationNotFound(id))
    }
    
    pub async fn get_by_external_id(&self, external_id: &str) -> Result<Option<Station>> {
        self.repo.get_by_external_id(external_id).await
    }
    
    pub async fn list(&self, page: u32, page_size: u32, active_only: bool) -> Result<StationListResponse> {
        let page_size = page_size.min(100).max(1);
        let (stations, total) = self.repo.list(page, page_size, active_only).await?;
        
        Ok(StationListResponse {
            stations,
            total,
            page,
            page_size,
        })
    }
    
    pub async fn update(&self, id: Uuid, req: UpdateStationRequest) -> Result<Station> {
        req.validate()?;
        
        // Check if station exists
        self.get_by_id(id).await?;
        
        self.repo.update(id, &req).await
    }
    
    pub async fn delete(&self, id: Uuid) -> Result<bool> {
        self.get_by_id(id).await?;
        self.repo.delete(id).await
    }
    
    pub async fn sync_from_gateway(&self, stations: Vec<GatewayStation>) -> Result<usize> {
        info!("Syncing {} stations from gateway", stations.len());
        let count = self.repo.sync_from_gateway(stations).await?;
        info!("Synced {} stations", count);
        Ok(count)
    }
}

/// Traffic data service
pub struct TrafficService {
    repo: TrafficRepo,
    station_repo: StationRepo,
}

impl TrafficService {
    pub fn new(pool: DatabasePool) -> Self {
        Self {
            repo: TrafficRepo::new(pool.clone()),
            station_repo: StationRepo::new(pool),
        }
    }

    async fn get_station(&self, id: Uuid) -> Result<Station> {
        self.station_repo.get_by_id(id).await?.ok_or(AppError::StationNotFound(id))
    }

    pub async fn ingest_batch(&self, station_id: Uuid, observations: Vec<IngestObservationWithTime>) -> Result<IngestResponse> {
        for obs in &observations {
            obs.validate()?;
        }
        self.get_station(station_id).await?;
        
        self.repo.ingest_batch(station_id, observations).await
    }
    
    pub async fn get_station_data(
        &self,
        station_id: Uuid,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
        limit: Option<i64>
    ) -> Result<Vec<TrafficObservation>> {
        if from >= to {
            return Err(AppError::BadRequest("'from' must be before 'to'".into()));
        }
        
        self.repo.get_station_data(station_id, from, to, limit).await
    }
    
    pub async fn get_latest(&self, station_id: Uuid, count: i64) -> Result<Vec<TrafficObservation>> {
        let count = count.min(1000).max(1);
        self.repo.get_latest(station_id, count).await
    }
    
    pub async fn get_hourly_aggregated(
        &self,
        station_id: Uuid,
        from: DateTime<Utc>,
        to: DateTime<Utc>
    ) -> Result<Vec<HourlyAggregated>> {
        if from >= to {
            return Err(AppError::BadRequest("'from' must be before 'to'".into()));
        }
        
        self.repo.get_hourly_aggregated(station_id, from, to).await
    }
    
    pub async fn get_daily_aggregated(
        &self,
        station_id: Uuid,
        from: DateTime<Utc>,
        to: DateTime<Utc>
    ) -> Result<Vec<DailyAggregated>> {
        if from >= to {
            return Err(AppError::BadRequest("'from' must be before 'to'".into()));
        }
        
        self.repo.get_daily_aggregated(station_id, from, to).await
    }
    
    /// Get training data for ML models
    pub async fn get_training_data(
        &self,
        station_id: Uuid,
        window_minutes: i32,
        limit: usize
    ) -> Result<Vec<f64>> {
        let to = Utc::now();
        let from = to - ChronoDuration::minutes(window_minutes as i64);
        
        let observations = self.repo.get_station_data(station_id, from, to, Some(limit as i64)).await?;
        
        // Extract vehicle_count as time series
        let values: Vec<f64> = observations
            .into_iter()
            .rev() // chronological order
            .map(|o| o.vehicle_count as f64)
            .collect();
        
        if values.len() < 10 {
            return Err(AppError::InsufficientData { required: 10, available: values.len() });
        }
        
        Ok(values)
    }
}

/// Forecasting service
pub struct ForecastService {
    repo: ForecastRepo,
    traffic_service: TrafficService,
    ml_engine: Arc<MlEngine>,
    config: Arc<Config>,
}

impl ForecastService {
    pub fn available_models(&self) -> Vec<ModelInfo> {
        self.ml_engine.get_available_models()
    }

    pub fn new(pool: DatabasePool, config: Arc<Config>) -> Self {
        let traffic_service = TrafficService::new(pool.clone());
        let ml_engine = Arc::new(MlEngine::new(config.ml.clone()));
        
        Self {
            repo: ForecastRepo::new(pool),
            traffic_service,
            ml_engine,
            config,
        }
    }
    
    pub async fn create_forecast(&self, req: CreateForecastRequest) -> Result<ForecastResponse> {
        self.create_forecast_for_request(req, None).await
    }

    async fn create_forecast_for_request(
        &self,
        req: CreateForecastRequest,
        request_id: Option<Uuid>,
    ) -> Result<ForecastResponse> {
        req.validate()?;
        
        let model_name = req.model_name.unwrap_or_else(|| self.config.ml.default_model.clone());
        let station = self.traffic_service.get_station(req.station_id).await?;
        
        let input_window = req.input_window_minutes.unwrap_or(60 * 24); // Default 24 hours
        
        // Get training data
        let training_data = self.traffic_service
            .get_training_data(req.station_id, input_window, 10000)
            .await?;
        
        // Prepare forecast input
        let input = ForecastInput {
            station_id: req.station_id,
            historical_data: training_data,
            horizon_minutes: req.forecast_horizon_minutes,
            model_name: model_name.clone(),
        };
        
        // Run inference
        let output = self.ml_engine.predict(input).await?;
        
        // Get station name for response
        let station_name = Some(station.name);
        let model_version = output.model_version;
        
        // Create forecast record
        let forecast_id = Uuid::new_v4();
        let now = Utc::now();
        let expires_at = now + ChronoDuration::minutes(req.forecast_horizon_minutes as i64 * 2);
        
        let predictions_json = serde_json::to_value(&output.predictions)?;
        let metrics_json = serde_json::to_value(&output.metrics)?;
        
        let forecast = Forecast {
            id: forecast_id,
            request_id,
            station_id: req.station_id,
            model_name: model_name.clone(),
            model_version: model_version.clone(),
            forecast_horizon_minutes: req.forecast_horizon_minutes,
            input_window_minutes: input_window,
            predictions: predictions_json,
            metrics: metrics_json,
            created_at: now,
            expires_at: Some(expires_at),
        };
        
        let saved = self.repo.create(&forecast).await?;
        
        Ok(ForecastResponse {
            id: forecast_id,
            station_id: req.station_id,
            station_name,
            model_name,
            model_version,
            forecast_horizon_minutes: req.forecast_horizon_minutes,
            input_window_minutes: input_window,
            predictions: output.predictions,
            metrics: output.metrics,
            created_at: saved.created_at,
        })
    }
    
    pub async fn get_forecast(&self, id: Uuid) -> Result<ForecastResponse> {
        let forecast = self.repo.get_by_id(id).await?
            .ok_or_else(|| AppError::ForecastNotFound(id))?;
        
        let predictions: Vec<ForecastPrediction> = serde_json::from_value(forecast.predictions)?;
        let metrics: ForecastMetrics = serde_json::from_value(forecast.metrics).unwrap_or_default();
        
        Ok(ForecastResponse {
            id: forecast.id,
            station_id: forecast.station_id,
            station_name: self.traffic_service.station_repo.get_by_id(forecast.station_id)
                .await?.map(|station| station.name),
            model_name: forecast.model_name,
            model_version: forecast.model_version,
            forecast_horizon_minutes: forecast.forecast_horizon_minutes,
            input_window_minutes: forecast.input_window_minutes,
            predictions,
            metrics,
            created_at: forecast.created_at,
        })
    }
    
    pub async fn list_forecasts(&self, station_id: Uuid, page: u32, page_size: u32) -> Result<ForecastListResponse> {
        let page_size = page_size.min(100).max(1);
        let offset = (page as i64) * (page_size as i64);
        
        let (forecasts, total) = self.repo.list_by_station(station_id, page_size as i64, offset).await?;
        
        Ok(ForecastListResponse {
            forecasts,
            total,
        })
    }
    
    pub async fn list_models(&self) -> Result<Vec<ModelInfo>> {
        Ok(self.available_models())
    }
    
    pub async fn get_model_metrics(&self, model_name: &str, model_version: &str, station_id: Option<Uuid>) -> Result<Vec<ModelMetrics>> {
        self.repo.get_model_metrics(model_name, model_version, station_id).await
    }
    
    /// Process forecast request from gateway (async job)
    pub async fn process_gateway_request(&self, req: GatewayForecastRequest) -> Result<ForecastResponse> {
        let create_req = CreateForecastRequest {
            station_id: req.station_id,
            model_name: req.model_name,
            forecast_horizon_minutes: req.forecast_horizon_minutes,
            input_window_minutes: None,
        };
        
        self.create_forecast_for_request(create_req, Some(req.request_id)).await
    }
}
