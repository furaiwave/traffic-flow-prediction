//! Database layer for Traffic Core (MySQL)

use sqlx::{mysql::MySqlPoolOptions, MySqlPool};
use std::time::Duration;
use tracing::info;
use crate::config::DatabaseConfig;
use crate::error::{AppError, Result};

const STATION_BY_ID: &str = r#"
    SELECT UNHEX(REPLACE(id, '-', '')) AS id, external_id, name,
           CAST(location_lat AS DOUBLE) AS location_lat,
           CAST(location_lng AS DOUBLE) AS location_lng,
           road_type, lane_count, speed_limit, sensor_type, metadata,
           is_active, created_at, updated_at
    FROM stations WHERE id = ?
"#;

const FORECAST_BY_ID: &str = r#"
    SELECT UNHEX(REPLACE(id, '-', '')) AS id,
           UNHEX(REPLACE(request_id, '-', '')) AS request_id,
           UNHEX(REPLACE(station_id, '-', '')) AS station_id,
           model_name, model_version, forecast_horizon_minutes,
           input_window_minutes, predictions, metrics, created_at, expires_at
    FROM forecasts WHERE id = ?
"#;

pub type DatabasePool = MySqlPool;

pub struct Database {
    pool: MySqlPool,
}

impl Database {
    pub async fn new(database_url: &str) -> Result<Self> {
        let pool = MySqlPoolOptions::new()
            .after_connect(|connection, _| Box::pin(async move {
                sqlx::query("SET time_zone = '+00:00'").execute(connection).await?;
                Ok(())
            }))
            .max_connections(20)
            .min_connections(5)
            .acquire_timeout(Duration::from_secs(10))
            .idle_timeout(Duration::from_secs(600))
            .max_lifetime(Duration::from_secs(1800))
            .connect(database_url)
            .await?;
        
        // Test connection
        sqlx::query("SELECT 1").execute(&pool).await?;
        
        info!("Database connection pool created");
        Ok(Self { pool })
    }
    
    pub async fn with_config(config: &DatabaseConfig) -> Result<Self> {
        let pool = MySqlPoolOptions::new()
            .after_connect(|connection, _| Box::pin(async move {
                sqlx::query("SET time_zone = '+00:00'").execute(connection).await?;
                Ok(())
            }))
            .max_connections(config.max_connections)
            .min_connections(config.min_connections)
            .acquire_timeout(Duration::from_secs(config.acquire_timeout_secs))
            .idle_timeout(Duration::from_secs(config.idle_timeout_secs))
            .max_lifetime(Duration::from_secs(config.max_lifetime_secs))
            .connect(&config.url)
            .await?;
        
        sqlx::query("SELECT 1").execute(&pool).await?;
        
        info!("Database connection pool created with custom config");
        Ok(Self { pool })
    }
    
    pub fn pool(&self) -> &MySqlPool {
        &self.pool
    }
    
    pub async fn migrate(&self) -> Result<()> {
        info!("Running database migrations...");
        
        // Create migrations table if not exists
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS _sqlx_migrations (
                version BIGINT PRIMARY KEY,
                description TEXT NOT NULL,
                installed_on TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
                success BOOLEAN NOT NULL,
                checksum BLOB NOT NULL,
                execution_time BIGINT NOT NULL
            )
            "#
        ).execute(&self.pool).await?;
        
        // Run embedded migrations
        let migrator = sqlx::migrate!("./migrations");
        migrator.run(&self.pool).await?;
        
        info!("Database migrations completed");
        Ok(())
    }
    
    pub async fn health_check(&self) -> Result<()> {
        sqlx::query("SELECT 1").execute(&self.pool).await?;
        Ok(())
    }
    
    pub async fn close(&self) {
        self.pool.close().await;
        info!("Database connection pool closed");
    }
}

// ==================== Repository Traits ====================

#[async_trait::async_trait]
pub trait StationRepository: Send + Sync {
    async fn create(&self, station: &crate::models::CreateStationRequest) -> Result<crate::models::Station>;
    async fn get_by_id(&self, id: uuid::Uuid) -> Result<Option<crate::models::Station>>;
    async fn get_by_external_id(&self, external_id: &str) -> Result<Option<crate::models::Station>>;
    async fn list(&self, page: u32, page_size: u32, active_only: bool) -> Result<(Vec<crate::models::Station>, i64)>;
    async fn update(&self, id: uuid::Uuid, req: &crate::models::UpdateStationRequest) -> Result<crate::models::Station>;
    async fn delete(&self, id: uuid::Uuid) -> Result<bool>;
    async fn sync_from_gateway(&self, stations: Vec<crate::models::GatewayStation>) -> Result<usize>;
}

#[async_trait::async_trait]
pub trait TrafficRepository: Send + Sync {
    async fn ingest_batch(&self, station_id: uuid::Uuid, observations: Vec<crate::models::IngestObservationWithTime>) -> Result<crate::models::IngestResponse>;
    async fn get_station_data(&self, station_id: uuid::Uuid, from: chrono::DateTime<chrono::Utc>, to: chrono::DateTime<chrono::Utc>, limit: Option<i64>) -> Result<Vec<crate::models::TrafficObservation>>;
    async fn get_latest(&self, station_id: uuid::Uuid, count: i64) -> Result<Vec<crate::models::TrafficObservation>>;
    async fn get_hourly_aggregated(&self, station_id: uuid::Uuid, from: chrono::DateTime<chrono::Utc>, to: chrono::DateTime<chrono::Utc>) -> Result<Vec<crate::models::HourlyAggregated>>;
    async fn get_daily_aggregated(&self, station_id: uuid::Uuid, from: chrono::DateTime<chrono::Utc>, to: chrono::DateTime<chrono::Utc>) -> Result<Vec<crate::models::DailyAggregated>>;
}

#[async_trait::async_trait]
pub trait ForecastRepository: Send + Sync {
    async fn create(&self, forecast: &crate::models::Forecast) -> Result<crate::models::Forecast>;
    async fn get_by_id(&self, id: uuid::Uuid) -> Result<Option<crate::models::Forecast>>;
    async fn list_by_station(&self, station_id: uuid::Uuid, limit: i64, offset: i64) -> Result<(Vec<crate::models::ForecastSummary>, i64)>;
    async fn get_model_metrics(&self, model_name: &str, model_version: &str, station_id: Option<uuid::Uuid>) -> Result<Vec<crate::models::ModelMetrics>>;
}

// ==================== Repository Implementations ====================

pub struct StationRepo {
    pool: MySqlPool,
}

impl StationRepo {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl StationRepository for StationRepo {
    async fn create(&self, req: &crate::models::CreateStationRequest) -> Result<crate::models::Station> {
        let id = uuid::Uuid::new_v4();
        let mut tx = self.pool.begin().await?;
        sqlx::query(r#"
            INSERT INTO stations (id, external_id, name, location_lat, location_lng, road_type, lane_count, speed_limit, sensor_type, metadata)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#)
            .bind(id.to_string())
            .bind(&req.external_id)
            .bind(&req.name)
            .bind(req.location_lat)
            .bind(req.location_lng)
            .bind(&req.road_type)
            .bind(req.lane_count)
            .bind(req.speed_limit)
            .bind(&req.sensor_type)
            .bind(req.metadata.clone().unwrap_or(serde_json::json!({})))
        .execute(&mut *tx)
        .await?;

        let row = sqlx::query_as::<_, crate::models::Station>(STATION_BY_ID)
            .bind(id.to_string())
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(AppError::StationNotFound(id))?;
        tx.commit().await?;
        Ok(row)
    }
    
    async fn get_by_id(&self, id: uuid::Uuid) -> Result<Option<crate::models::Station>> {
        let station = sqlx::query_as::<_, crate::models::Station>(STATION_BY_ID)
            .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(station)
    }
    
    async fn get_by_external_id(&self, external_id: &str) -> Result<Option<crate::models::Station>> {
        let station = sqlx::query_as::<_, crate::models::Station>(r#"
            SELECT UNHEX(REPLACE(id, '-', '')) AS id, external_id, name, CAST(location_lat AS DOUBLE) AS location_lat, CAST(location_lng AS DOUBLE) AS location_lng, road_type, lane_count, speed_limit, sensor_type, metadata, is_active, created_at, updated_at
            FROM stations WHERE external_id = ?
            "#)
            .bind(external_id)
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(station)
    }
    
    async fn list(&self, page: u32, page_size: u32, active_only: bool) -> Result<(Vec<crate::models::Station>, i64)> {
        let offset = (page as u64) * (page_size as u64);
        
        let total = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM stations WHERE (NOT ? OR is_active = TRUE)",
        )
            .bind(active_only)
            .fetch_one(&self.pool)
            .await?;

        let stations = sqlx::query_as::<_, crate::models::Station>(r#"
            SELECT UNHEX(REPLACE(id, '-', '')) AS id, external_id, name,
                   CAST(location_lat AS DOUBLE) AS location_lat,
                   CAST(location_lng AS DOUBLE) AS location_lng,
                   road_type, lane_count, speed_limit, sensor_type, metadata,
                   is_active, created_at, updated_at
            FROM stations WHERE (NOT ? OR is_active = TRUE)
            ORDER BY created_at DESC, id ASC
            LIMIT ? OFFSET ?
            "#)
            .bind(active_only)
            .bind(page_size as u64)
            .bind(offset)
            .fetch_all(&self.pool)
            .await?;
        
        Ok((stations, total))
    }
    
    async fn update(&self, id: uuid::Uuid, req: &crate::models::UpdateStationRequest) -> Result<crate::models::Station> {
        let mut tx = self.pool.begin().await?;
        sqlx::query(r#"
            UPDATE stations SET
                name = COALESCE(?, name),
                location_lat = COALESCE(?, location_lat),
                location_lng = COALESCE(?, location_lng),
                road_type = COALESCE(?, road_type),
                lane_count = COALESCE(?, lane_count),
                speed_limit = COALESCE(?, speed_limit),
                sensor_type = COALESCE(?, sensor_type),
                metadata = COALESCE(?, metadata),
                is_active = COALESCE(?, is_active),
                updated_at = NOW()
            WHERE id = ?
            "#)
            .bind(&req.name)
            .bind(req.location_lat)
            .bind(req.location_lng)
            .bind(&req.road_type)
            .bind(req.lane_count)
            .bind(req.speed_limit)
            .bind(&req.sensor_type)
            .bind(req.metadata.clone())
            .bind(req.is_active)
            .bind(id.to_string())
        .execute(&mut *tx)
        .await?;

        let row = sqlx::query_as::<_, crate::models::Station>(STATION_BY_ID)
            .bind(id.to_string())
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(AppError::StationNotFound(id))?;
        tx.commit().await?;
        Ok(row)
    }
    
    async fn delete(&self, id: uuid::Uuid) -> Result<bool> {
        let result = sqlx::query("DELETE FROM stations WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;
        
        Ok(result.rows_affected() > 0)
    }
    
    async fn sync_from_gateway(&self, stations: Vec<crate::models::GatewayStation>) -> Result<usize> {
        let mut tx = self.pool.begin().await?;
        let mut count = 0;
        
        for station in stations {
            let station_id = station.id.to_string();
            let result = sqlx::query(r#"
                INSERT INTO stations (id, external_id, name, location_lat, location_lng, road_type, lane_count, speed_limit, sensor_type, is_active, updated_at)
                VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, NOW())
                ON DUPLICATE KEY UPDATE
                    external_id = VALUES(external_id),
                    name = VALUES(name),
                    location_lat = VALUES(location_lat),
                    location_lng = VALUES(location_lng),
                    road_type = VALUES(road_type),
                    lane_count = VALUES(lane_count),
                    speed_limit = VALUES(speed_limit),
                    sensor_type = IF(?, VALUES(sensor_type), sensor_type),
                    is_active = VALUES(is_active),
                    updated_at = NOW()
                "#)
                .bind(&station_id)
                .bind(&station.external_id)
                .bind(station.name)
                .bind(station.location_lat)
                .bind(station.location_lng)
                .bind(station.road_type)
                .bind(station.lane_count)
                .bind(station.speed_limit)
                .bind(station.sensor_type.as_ref().and_then(|value| value.as_deref()))
                .bind(station.is_active)
                .bind(station.sensor_type.is_some())
            .execute(&mut *tx)
            .await;
            let result = match result {
                Err(sqlx::Error::Database(error)) if error.is_unique_violation() => {
                    return Err(AppError::Conflict(format!(
                        "Station '{}' already has a different identity", station.external_id
                    )));
                }
                result => result?,
            };

            let stored_id: Option<String> = sqlx::query_scalar(
                "SELECT id FROM stations WHERE external_id = ?",
            )
            .bind(&station.external_id)
            .fetch_optional(&mut *tx)
            .await?;
            if stored_id.as_deref() != Some(station_id.as_str()) {
                return Err(AppError::Conflict(format!(
                    "Station '{}' already has a different identity", station.external_id
                )));
            }
            
            if result.rows_affected() > 0 {
                count += 1;
            }
        }
        
        tx.commit().await?;
        Ok(count)
    }
}

pub struct TrafficRepo {
    pool: MySqlPool,
}

impl TrafficRepo {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl TrafficRepository for TrafficRepo {
    async fn ingest_batch(&self, station_id: uuid::Uuid, observations: Vec<crate::models::IngestObservationWithTime>) -> Result<crate::models::IngestResponse> {
        let mut inserted = 0;
        let mut failed = 0;
        let mut errors = Vec::new();
        
        let mut tx = self.pool.begin().await?;
        
        for obs in observations {
            let vehicle_types_json = obs.data.vehicle_types
                .map(|v| serde_json::to_value(v).unwrap_or(serde_json::json!({})))
                .unwrap_or(serde_json::json!({}));
            
            let weather_json = obs.data.weather_data
                .map(|v| serde_json::to_value(v).unwrap_or(serde_json::json!({})))
                .unwrap_or(serde_json::json!({}));
            
            let result = sqlx::query(r#"
                INSERT INTO traffic_observations (time, station_id, vehicle_count, avg_speed_kmh, occupancy_percent, vehicle_types, weather_data, quality_score, source)
                VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
                ON DUPLICATE KEY UPDATE
                    vehicle_count = VALUES(vehicle_count),
                    avg_speed_kmh = VALUES(avg_speed_kmh),
                    occupancy_percent = VALUES(occupancy_percent),
                    vehicle_types = VALUES(vehicle_types),
                    weather_data = VALUES(weather_data),
                    quality_score = VALUES(quality_score),
                    source = VALUES(source)
                "#)
                .bind(obs.time)
                .bind(station_id.to_string())
                .bind(obs.data.vehicle_count)
                .bind(obs.data.avg_speed_kmh)
                .bind(obs.data.occupancy_percent)
                .bind(vehicle_types_json)
                .bind(weather_json)
                .bind(obs.data.quality_score.unwrap_or(1.0))
                .bind(obs.data.source.as_deref().unwrap_or("sensor"))
            .execute(&mut *tx)
            .await;
            
            match result {
                Ok(_) => inserted += 1,
                Err(e) => {
                    failed += 1;
                    errors.push(format!("Time {}: {}", obs.time, e));
                }
            }
        }
        
        tx.commit().await?;
        
        Ok(crate::models::IngestResponse { inserted, failed, errors })
    }
    
    async fn get_station_data(&self, station_id: uuid::Uuid, from: chrono::DateTime<chrono::Utc>, to: chrono::DateTime<chrono::Utc>, limit: Option<i64>) -> Result<Vec<crate::models::TrafficObservation>> {
        let limit = limit.unwrap_or(10000);
        
        let observations = sqlx::query_as::<_, crate::models::TrafficObservation>(r#"
            SELECT time, UNHEX(REPLACE(station_id, '-', '')) AS station_id, vehicle_count, CAST(avg_speed_kmh AS DOUBLE) AS avg_speed_kmh, CAST(occupancy_percent AS DOUBLE) AS occupancy_percent, vehicle_types, weather_data, CAST(quality_score AS DOUBLE) AS quality_score, source
            FROM traffic_observations
            WHERE station_id = ? AND time >= ? AND time <= ?
            ORDER BY time DESC
            LIMIT ?
            "#)
            .bind(station_id.to_string())
            .bind(from)
            .bind(to)
            .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        
        Ok(observations)
    }
    
    async fn get_latest(&self, station_id: uuid::Uuid, count: i64) -> Result<Vec<crate::models::TrafficObservation>> {
        let observations = sqlx::query_as::<_, crate::models::TrafficObservation>(r#"
            SELECT time, UNHEX(REPLACE(station_id, '-', '')) AS station_id, vehicle_count, CAST(avg_speed_kmh AS DOUBLE) AS avg_speed_kmh, CAST(occupancy_percent AS DOUBLE) AS occupancy_percent, vehicle_types, weather_data, CAST(quality_score AS DOUBLE) AS quality_score, source
            FROM traffic_observations
            WHERE station_id = ?
            ORDER BY time DESC
            LIMIT ?
            "#)
            .bind(station_id.to_string())
            .bind(count)
        .fetch_all(&self.pool)
        .await?;
        
        Ok(observations)
    }
    
    async fn get_hourly_aggregated(&self, station_id: uuid::Uuid, from: chrono::DateTime<chrono::Utc>, to: chrono::DateTime<chrono::Utc>) -> Result<Vec<crate::models::HourlyAggregated>> {
        let data = sqlx::query_as::<_, crate::models::HourlyAggregated>(r#"
            SELECT CAST(DATE_FORMAT(time, '%Y-%m-%d %H:00:00') AS DATETIME) AS bucket,
                   UNHEX(REPLACE(station_id, '-', '')) AS station_id,
                   COUNT(*) AS observation_count, CAST(SUM(vehicle_count) AS SIGNED) AS total_vehicles,
                   CAST(AVG(vehicle_count) AS DOUBLE) AS avg_vehicles_per_obs,
                   CAST(AVG(avg_speed_kmh) AS DOUBLE) AS avg_speed_kmh,
                   CAST(MAX(avg_speed_kmh) AS DOUBLE) AS max_speed_kmh,
                   CAST(MIN(avg_speed_kmh) AS DOUBLE) AS min_speed_kmh,
                   CAST(AVG(occupancy_percent) AS DOUBLE) AS avg_occupancy,
                   CAST(MAX(occupancy_percent) AS DOUBLE) AS max_occupancy
            FROM traffic_observations
            WHERE station_id = ? AND time >= ? AND time <= ?
            GROUP BY bucket, station_id
            ORDER BY bucket DESC
            "#)
            .bind(station_id.to_string())
            .bind(from)
            .bind(to)
        .fetch_all(&self.pool)
        .await?;
        
        Ok(data)
    }
    
    async fn get_daily_aggregated(&self, station_id: uuid::Uuid, from: chrono::DateTime<chrono::Utc>, to: chrono::DateTime<chrono::Utc>) -> Result<Vec<crate::models::DailyAggregated>> {
        let data = sqlx::query_as::<_, crate::models::DailyAggregated>(r#"
            SELECT CAST(DATE(time) AS DATETIME) AS bucket,
                   UNHEX(REPLACE(station_id, '-', '')) AS station_id,
                   COUNT(*) AS observation_count, CAST(SUM(vehicle_count) AS SIGNED) AS total_vehicles,
                   CAST(AVG(vehicle_count) AS DOUBLE) AS avg_vehicles_per_obs,
                   CAST(AVG(avg_speed_kmh) AS DOUBLE) AS avg_speed_kmh,
                   CAST(MAX(avg_speed_kmh) AS DOUBLE) AS max_speed_kmh,
                   CAST(MIN(avg_speed_kmh) AS DOUBLE) AS min_speed_kmh,
                   CAST(AVG(occupancy_percent) AS DOUBLE) AS avg_occupancy
            FROM traffic_observations
            WHERE station_id = ? AND time >= ? AND time <= ?
            GROUP BY bucket, station_id
            ORDER BY bucket DESC
            "#)
            .bind(station_id.to_string())
            .bind(from)
            .bind(to)
        .fetch_all(&self.pool)
        .await?;
        
        Ok(data)
    }
}

pub struct ForecastRepo {
    pool: MySqlPool,
}

impl ForecastRepo {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl ForecastRepository for ForecastRepo {
    async fn create(&self, forecast: &crate::models::Forecast) -> Result<crate::models::Forecast> {
        let mut tx = self.pool.begin().await?;
        sqlx::query(r#"
            INSERT INTO forecasts (id, request_id, station_id, model_name, model_version, forecast_horizon_minutes, input_window_minutes, predictions, metrics, expires_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#)
            .bind(forecast.id.to_string())
            .bind(forecast.request_id.map(|id| id.to_string()))
            .bind(forecast.station_id.to_string())
            .bind(&forecast.model_name)
            .bind(&forecast.model_version)
            .bind(forecast.forecast_horizon_minutes)
            .bind(forecast.input_window_minutes)
            .bind(&forecast.predictions)
            .bind(&forecast.metrics)
            .bind(forecast.expires_at)
        .execute(&mut *tx)
        .await?;

        let row = sqlx::query_as::<_, crate::models::Forecast>(FORECAST_BY_ID)
            .bind(forecast.id.to_string())
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(AppError::ForecastNotFound(forecast.id))?;
        tx.commit().await?;
        Ok(row)
    }
    
    async fn get_by_id(&self, id: uuid::Uuid) -> Result<Option<crate::models::Forecast>> {
        let forecast = sqlx::query_as::<_, crate::models::Forecast>(FORECAST_BY_ID)
            .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(forecast)
    }
    
    async fn list_by_station(&self, station_id: uuid::Uuid, limit: i64, offset: i64) -> Result<(Vec<crate::models::ForecastSummary>, i64)> {
        let total: i64 = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM forecasts WHERE station_id = ?")
            .bind(station_id.to_string())
        .fetch_one(&self.pool)
        .await?;
        
        let forecasts = sqlx::query_as::<_, crate::models::ForecastSummary>(r#"
            SELECT UNHEX(REPLACE(id, '-', '')) AS id, UNHEX(REPLACE(station_id, '-', '')) AS station_id, model_name, model_version, forecast_horizon_minutes, created_at, expires_at
            FROM forecasts
            WHERE station_id = ?
            ORDER BY created_at DESC, id ASC
            LIMIT ? OFFSET ?
            "#)
            .bind(station_id.to_string())
            .bind(limit)
            .bind(offset)
        .fetch_all(&self.pool)
        .await?;
        
        Ok((forecasts, total))
    }
    
    async fn get_model_metrics(&self, model_name: &str, model_version: &str, station_id: Option<uuid::Uuid>) -> Result<Vec<crate::models::ModelMetrics>> {
        let metrics = if let Some(station_id) = station_id {
            sqlx::query_as::<_, crate::models::ModelMetrics>(r#"
                SELECT model_name, model_version, UNHEX(REPLACE(station_id, '-', '')) AS station_id, evaluation_period_start, evaluation_period_end, CAST(mae AS DOUBLE) AS mae, CAST(rmse AS DOUBLE) AS rmse, CAST(mape AS DOUBLE) AS mape, CAST(smape AS DOUBLE) AS smape, sample_count, metadata, created_at
                FROM model_metrics
                WHERE model_name = ? AND model_version = ? AND station_id = ?
                ORDER BY evaluation_period_start DESC
                "#)
                .bind(model_name)
                .bind(model_version)
                .bind(station_id.to_string())
            .fetch_all(&self.pool)
            .await?
        } else {
            sqlx::query_as::<_, crate::models::ModelMetrics>(r#"
                SELECT model_name, model_version, UNHEX(REPLACE(station_id, '-', '')) AS station_id, evaluation_period_start, evaluation_period_end, CAST(mae AS DOUBLE) AS mae, CAST(rmse AS DOUBLE) AS rmse, CAST(mape AS DOUBLE) AS mape, CAST(smape AS DOUBLE) AS smape, sample_count, metadata, created_at
                FROM model_metrics
                WHERE model_name = ? AND model_version = ?
                ORDER BY evaluation_period_start DESC
                "#)
                .bind(model_name)
                .bind(model_version)
            .fetch_all(&self.pool)
            .await?
        };
        
        Ok(metrics)
    }
}
