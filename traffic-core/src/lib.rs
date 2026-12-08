//! Traffic Core Library
//! 
//! This crate provides the core functionality for traffic flow analysis and forecasting.

pub mod config;
pub mod error;
pub mod models;
pub mod db;
pub mod services;
pub mod api;
pub mod ml;

use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<config::Config>,
    pub db: Arc<db::Database>,
    pub traffic_service: Arc<services::TrafficService>,
    pub forecast_service: Arc<services::ForecastService>,
    pub station_service: Arc<services::StationService>,
}

#[cfg(test)]
mod tests {
    
    use crate::ml::{MlEngine, ForecastInput};
    use crate::config::MlConfig;
    use uuid::Uuid;
    

    #[test]
    fn test_ml_engine_creation() {
        let config = MlConfig::default();
        let engine = MlEngine::new(config);
        
        assert!(!engine.get_available_models().is_empty());
        assert!(engine.get_available_models().iter().any(|model| model.name == "arima_v1"));
        assert!(engine.get_available_models().iter().any(|model| model.name == "linear_v1"));
        assert!(engine.get_available_models().iter().any(|model| model.name == "moving_avg_v1"));
        assert!(engine.get_available_models().iter().any(|model| model.name == "exp_smoothing_v1"));
        assert!(engine.get_available_models().iter().any(|model| model.name == "rf_v1"));
    }

    #[test]
    fn test_available_models() {
        let config = MlConfig::default();
        let engine = MlEngine::new(config);
        let models = engine.get_available_models();
        
        assert_eq!(models.len(), 5);
        assert!(models.iter().any(|m| m.name == "arima_v1"));
        assert!(models.iter().any(|m| m.name == "linear_v1"));
    }

    #[tokio::test]
    async fn rejects_invalid_forecast_inputs() {
        let engine = MlEngine::new(MlConfig::default());
        let mut input = ForecastInput {
            station_id: Uuid::new_v4(),
            historical_data: vec![100.0; 20],
            horizon_minutes: -1,
            model_name: "moving_avg_v1".to_string(),
        };
        assert!(matches!(engine.predict(input.clone()).await, Err(crate::error::AppError::BadRequest(_))));

        input.horizon_minutes = 10;
        input.historical_data[0] = f64::NAN;
        assert!(matches!(engine.predict(input).await, Err(crate::error::AppError::BadRequest(_))));
    }

    #[tokio::test]
    async fn test_arima_forecast() {
        let config = MlConfig::default();
        let engine = MlEngine::new(config);
        
        // Generate test data: simple trend with noise
        let data: Vec<f64> = (0..100).map(|i| 50.0 + i as f64 * 0.1 + (i as f64 * 0.5).sin() * 5.0).collect();
        
        let input = ForecastInput {
            station_id: Uuid::new_v4(),
            historical_data: data,
            horizon_minutes: 10,
            model_name: "arima_v1".to_string(),
        };
        
        let result = engine.predict(input).await;
        assert!(result.is_ok());
        
        let output = result.unwrap();
        assert_eq!(output.predictions.len(), 10);
        assert!(output.metrics.mae.is_some());
    }

    #[tokio::test]
    async fn test_linear_forecast() {
        let config = MlConfig::default();
        let engine = MlEngine::new(config);
        
        let data: Vec<f64> = (0..100).map(|i| 100.0 + i as f64 * 0.5).collect();
        
        let input = ForecastInput {
            station_id: Uuid::new_v4(),
            historical_data: data,
            horizon_minutes: 5,
            model_name: "linear_v1".to_string(),
        };
        
        let result = engine.predict(input).await;
        assert!(result.is_ok());
        
        let output = result.unwrap();
        assert_eq!(output.predictions.len(), 5);
    }

    #[tokio::test]
    async fn test_moving_average_forecast() {
        let config = MlConfig::default();
        let engine = MlEngine::new(config);
        
        let data: Vec<f64> = vec![100.0; 20]; // Constant data
        
        let input = ForecastInput {
            station_id: Uuid::new_v4(),
            historical_data: data,
            horizon_minutes: 5,
            model_name: "moving_avg_v1".to_string(),
        };
        
        let result = engine.predict(input).await;
        assert!(result.is_ok());
        
        let output = result.unwrap();
        assert_eq!(output.predictions.len(), 5);
        // All predictions should be close to 100
        for pred in output.predictions {
            assert!((pred.vehicle_count - 100.0).abs() < 1.0);
        }
    }

    #[tokio::test]
    async fn test_exp_smoothing_forecast() {
        let config = MlConfig::default();
        let engine = MlEngine::new(config);
        
        let data: Vec<f64> = (0..50).map(|i| 50.0 + (i as f64 * 0.3).sin() * 10.0).collect();
        
        let input = ForecastInput {
            station_id: Uuid::new_v4(),
            historical_data: data,
            horizon_minutes: 5,
            model_name: "exp_smoothing_v1".to_string(),
        };
        
        let result = engine.predict(input).await;
        assert!(result.is_ok());
        
        let output = result.unwrap();
        assert_eq!(output.predictions.len(), 5);
    }

    #[tokio::test]
    async fn test_random_forest_forecast() {
        let config = MlConfig::default();
        let engine = MlEngine::new(config);
        
        let data: Vec<f64> = (0..100).map(|i| 50.0 + i as f64 * 0.1 + (i as f64 * 0.5).sin() * 5.0).collect();
        
        let input = ForecastInput {
            station_id: Uuid::new_v4(),
            historical_data: data,
            horizon_minutes: 5,
            model_name: "rf_v1".to_string(),
        };
        
        let result = engine.predict(input).await;
        assert!(result.is_ok());
        
        let output = result.unwrap();
        assert_eq!(output.predictions.len(), 5);
    }

    #[test]
    fn test_config_defaults() {
        let config = crate::config::Config::default();
        
        assert_eq!(config.server.port, 8080);
        assert_eq!(config.server.host, "0.0.0.0");
        assert!(config.database.url.contains("traffic_data"));
        assert_eq!(config.ml.default_model, "arima_v1");
    }

    #[test]
    fn test_model_info() {
        let config = MlConfig::default();
        let engine = MlEngine::new(config);
        let models = engine.get_available_models();
        
        for model in models {
            assert!(!model.name.is_empty());
            assert!(!model.version.is_empty());
            assert!(!model.description.is_empty());
            assert!(model.min_input_window > 0);
            assert!(model.max_input_window >= model.min_input_window);
        }
    }
}
