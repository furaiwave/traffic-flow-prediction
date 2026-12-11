//! Traffic Core - High-performance traffic flow analysis and forecasting
//! 
//! This is the Rust backend service handling:
//! - Real-time traffic data ingestion
//! - Time-series data storage (MySQL)
//! - ML-based traffic forecasting
//! - REST API for Gateway communication

use std::sync::Arc;
use axum::{
    Router,
    routing::{get, post},
    serve,
};
use tower::ServiceBuilder;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
    compression::CompressionLayer,
    limit::RequestBodyLimitLayer,
    timeout::TimeoutLayer,
};
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};


use traffic_core::config::Config;
use traffic_core::db::Database;
use traffic_core::services::{TrafficService, ForecastService, StationService};
use traffic_core::api::{health, stations, forecast, data_ingest};

use traffic_core::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    init_tracing()?;
    
    dotenvy::dotenv().ok();

    // Load configuration
    let config = Arc::new(Config::load()?);
    info!("Configuration loaded");
    
    // Initialize database connection
    let db = Database::with_config(&config.database).await?;
    info!("Database connected");
    
    // Run migrations
    db.migrate().await?;
    info!("Migrations applied");
    
    // Initialize services
    let station_service = StationService::new(db.pool().clone());
    let traffic_service = TrafficService::new(db.pool().clone());
    let forecast_service = ForecastService::new(db.pool().clone(), config.clone());
    
    let state = AppState {
        config: config.clone(),
        db: Arc::new(db),
        traffic_service: Arc::new(traffic_service),
        forecast_service: Arc::new(forecast_service),
        station_service: Arc::new(station_service),
    };
    
    // Build router
    let app = create_router(state);
    
    // Start server
    let addr = format!("{}:{}", config.server.host, config.server.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    info!("🚀 Traffic Core server listening on {}", addr);
    
    serve(listener, app).await?;
    
    Ok(())
}

fn init_tracing() -> anyhow::Result<()> {
    let fmt_layer = tracing_subscriber::fmt::layer()
        .with_target(true)
        .with_thread_ids(true)
        .with_file(true)
        .with_line_number(true);
    
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "info,traffic_core=debug,tower_http=debug".into());
    
    tracing_subscriber::registry()
        .with(filter)
        .with(fmt_layer)
        .init();
    
    Ok(())
}

fn create_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);
    
    Router::new()
        // Health & Info
        .route("/api/v1/health", get(health::health_check))
        .route("/api/v1/info", get(health::server_info))
        
        // Stations
        .route("/api/v1/stations", get(stations::list_stations))
        .route("/api/v1/stations/:id", get(stations::get_station))
        .route("/api/v1/stations", post(stations::create_station))
        .route("/api/v1/stations/:id", axum::routing::put(stations::update_station))
        .route("/api/v1/stations/:id", axum::routing::delete(stations::delete_station))
        
        // Traffic Data
        .route("/api/v1/data/ingest", post(data_ingest::ingest_batch))
        .route("/api/v1/data/station/:station_id", get(data_ingest::get_station_data))
        .route("/api/v1/data/station/:station_id/latest", get(data_ingest::get_latest))
        .route("/api/v1/data/station/:station_id/analysis", get(data_ingest::get_analysis))
        .route("/api/v1/data/aggregated/hourly", get(data_ingest::get_hourly_aggregated))
        .route("/api/v1/data/aggregated/daily", get(data_ingest::get_daily_aggregated))
        
        .route("/api/v1/data/station/:station_id/aggregated/hourly", get(data_ingest::get_station_hourly_aggregated))
        .route("/api/v1/data/station/:station_id/aggregated/daily", get(data_ingest::get_station_daily_aggregated))

        // Forecasting
        .route("/api/v1/forecast", post(forecast::create_forecast))
        .route("/api/v1/forecast/:id", get(forecast::get_forecast))
        .route("/api/v1/forecast/station/:station_id", get(forecast::list_forecasts))
        .route("/api/v1/forecast/models", get(forecast::list_models))
        .route("/api/v1/forecast/models/:name/metrics", get(forecast::get_model_metrics))
        
        // Internal/Gateway endpoints
        .route("/internal/stations/sync", post(stations::sync_from_gateway))
        .route("/internal/forecast/request", post(forecast::process_forecast_request))
        
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(CompressionLayer::new())
                .layer(RequestBodyLimitLayer::new(10 * 1024 * 1024)) // 10MB
                .layer(TimeoutLayer::new(std::time::Duration::from_secs(30)))
                .layer(cors)
        )
        .with_state(state)
}