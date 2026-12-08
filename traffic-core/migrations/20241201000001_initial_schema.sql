-- Initial schema for Traffic Core (MySQL)

-- Stations table
CREATE TABLE IF NOT EXISTS stations (
    id CHAR(36) PRIMARY KEY,
    external_id VARCHAR(100) UNIQUE NOT NULL,
    name VARCHAR(255) NOT NULL,
    location_lat DECIMAL(10, 8) NOT NULL,
    location_lng DECIMAL(11, 8) NOT NULL,
    road_type VARCHAR(50),
    lane_count INT,
    speed_limit INT,
    sensor_type VARCHAR(50),
    metadata JSON DEFAULT (JSON_OBJECT()),
    is_active BOOLEAN DEFAULT TRUE,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    INDEX idx_stations_location (location_lat, location_lng),
    INDEX idx_stations_external_id (external_id),
    INDEX idx_stations_active (is_active)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Traffic observations table (partitioned by time for performance)
CREATE TABLE IF NOT EXISTS traffic_observations (
    time TIMESTAMP NOT NULL,
    station_id CHAR(36) NOT NULL,
    vehicle_count INT NOT NULL,
    avg_speed_kmh DECIMAL(6, 2),
    occupancy_percent DECIMAL(5, 2),
    vehicle_types JSON DEFAULT (JSON_OBJECT()),
    weather_data JSON DEFAULT (JSON_OBJECT()),
    quality_score DECIMAL(3, 2) DEFAULT 1.0,
    source VARCHAR(50) DEFAULT 'sensor',
    PRIMARY KEY (time, station_id),
    INDEX idx_traffic_obs_station_time (station_id, time DESC),
    INDEX idx_traffic_obs_time (time DESC)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci
PARTITION BY RANGE (UNIX_TIMESTAMP(time)) (
    PARTITION p202401 VALUES LESS THAN (UNIX_TIMESTAMP('2024-02-01')),
    PARTITION p202402 VALUES LESS THAN (UNIX_TIMESTAMP('2024-03-01')),
    PARTITION p202403 VALUES LESS THAN (UNIX_TIMESTAMP('2024-04-01')),
    PARTITION p202404 VALUES LESS THAN (UNIX_TIMESTAMP('2024-05-01')),
    PARTITION p202405 VALUES LESS THAN (UNIX_TIMESTAMP('2024-06-01')),
    PARTITION p202406 VALUES LESS THAN (UNIX_TIMESTAMP('2024-07-01')),
    PARTITION p202407 VALUES LESS THAN (UNIX_TIMESTAMP('2024-08-01')),
    PARTITION p202408 VALUES LESS THAN (UNIX_TIMESTAMP('2024-09-01')),
    PARTITION p202409 VALUES LESS THAN (UNIX_TIMESTAMP('2024-10-01')),
    PARTITION p202410 VALUES LESS THAN (UNIX_TIMESTAMP('2024-11-01')),
    PARTITION p202411 VALUES LESS THAN (UNIX_TIMESTAMP('2024-12-01')),
    PARTITION p202412 VALUES LESS THAN (UNIX_TIMESTAMP('2025-01-01')),
    PARTITION pmax VALUES LESS THAN MAXVALUE
);

-- Hourly aggregated table (maintained by application or cron)
CREATE TABLE IF NOT EXISTS traffic_hourly (
    bucket TIMESTAMP NOT NULL,
    station_id CHAR(36) NOT NULL,
    observation_count BIGINT NOT NULL,
    total_vehicles BIGINT NOT NULL,
    avg_vehicles_per_obs DECIMAL(10, 2) NOT NULL,
    avg_speed_kmh DECIMAL(6, 2),
    max_speed_kmh DECIMAL(6, 2),
    min_speed_kmh DECIMAL(6, 2),
    avg_occupancy DECIMAL(5, 2),
    max_occupancy DECIMAL(5, 2),
    PRIMARY KEY (bucket, station_id),
    INDEX idx_traffic_hourly_station_bucket (station_id, bucket DESC)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Daily aggregated table
CREATE TABLE IF NOT EXISTS traffic_daily (
    bucket DATE NOT NULL,
    station_id CHAR(36) NOT NULL,
    observation_count BIGINT NOT NULL,
    total_vehicles BIGINT NOT NULL,
    avg_vehicles_per_obs DECIMAL(10, 2) NOT NULL,
    avg_speed_kmh DECIMAL(6, 2),
    max_speed_kmh DECIMAL(6, 2),
    min_speed_kmh DECIMAL(6, 2),
    avg_occupancy DECIMAL(5, 2),
    PRIMARY KEY (bucket, station_id),
    INDEX idx_traffic_daily_station_bucket (station_id, bucket DESC)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Forecasts table
CREATE TABLE IF NOT EXISTS forecasts (
    id CHAR(36) PRIMARY KEY,
    request_id CHAR(36),
    station_id CHAR(36) NOT NULL,
    model_name VARCHAR(100) NOT NULL,
    model_version VARCHAR(50) NOT NULL,
    forecast_horizon_minutes INT NOT NULL,
    input_window_minutes INT NOT NULL,
    predictions JSON NOT NULL,
    metrics JSON DEFAULT (JSON_OBJECT()),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    expires_at TIMESTAMP NULL,
    INDEX idx_forecasts_station_created (station_id, created_at DESC),
    INDEX idx_forecasts_request_id (request_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Model metrics table
CREATE TABLE IF NOT EXISTS model_metrics (
    id CHAR(36) PRIMARY KEY,
    model_name VARCHAR(100) NOT NULL,
    model_version VARCHAR(50) NOT NULL,
    station_id CHAR(36),
    evaluation_period_start TIMESTAMP NOT NULL,
    evaluation_period_end TIMESTAMP NOT NULL,
    mae DECIMAL(10, 4),
    rmse DECIMAL(10, 4),
    mape DECIMAL(10, 4),
    smape DECIMAL(10, 4),
    sample_count INT,
    metadata JSON DEFAULT (JSON_OBJECT()),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    INDEX idx_model_metrics_model_station (model_name, model_version, station_id),
    INDEX idx_model_metrics_period (evaluation_period_start, evaluation_period_end)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Sample stations
INSERT INTO stations (id, external_id, name, location_lat, location_lng, road_type, lane_count, speed_limit, sensor_type) VALUES
(UUID(), 'STATION_001', 'Kyiv - Khreshchatyk St', 50.4501, 30.5234, 'urban', 4, 60, 'inductive_loop'),
(UUID(), 'STATION_002', 'Kyiv - Prospekt Peremohy', 50.4547, 30.4422, 'highway', 6, 90, 'radar'),
(UUID(), 'STATION_003', 'Kyiv - Vatutina Ave', 50.4123, 30.5678, 'arterial', 4, 60, 'camera'),
(UUID(), 'STATION_004', 'Lviv - Svobody Ave', 49.8397, 24.0297, 'urban', 4, 50, 'inductive_loop'),
(UUID(), 'STATION_005', 'Odessa - Deribasivska St', 46.4825, 30.7233, 'pedestrian', 2, 30, 'camera')
ON DUPLICATE KEY UPDATE name=VALUES(name);