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
pub mod timeseries;
pub mod analysis;
pub mod dataset;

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
    use std::f64::consts::PI;

    use chrono::{TimeZone, Utc};

    use crate::config::MlConfig;
    use crate::error::AppError;
    use crate::ml::{MlEngine, AUTO_MODEL};
    use crate::timeseries::TimeSeries;

    const MODELS: [&str; 7] = [
        "arima_v1",
        "exp_smoothing_v1",
        "linear_v1",
        "moving_avg_v1",
        "rf_v1",
        "sarima_v1",
        "seasonal_naive_v1",
    ];

    fn engine() -> MlEngine {
        MlEngine::new(MlConfig::default())
    }

    fn series(values: Vec<f64>) -> TimeSeries {
        TimeSeries {
            start: Utc.with_ymd_and_hms(2024, 3, 4, 0, 0, 0).unwrap(),
            step_minutes: 5,
            observed: values.len(),
            values,
        }
    }

    /// Several days of 5-minute data with a clean daily cycle.
    fn daily_cycle(days: usize) -> TimeSeries {
        series((0..days * 288).map(|i| 100.0 + 50.0 * (2.0 * PI * i as f64 / 288.0).sin()).collect())
    }

    #[test]
    fn registers_all_models() {
        let names: Vec<String> = engine().get_available_models().into_iter().map(|model| model.name).collect();
        assert_eq!(names, MODELS);
    }

    #[test]
    fn model_info_is_complete() {
        for model in engine().get_available_models() {
            assert!(!model.version.is_empty());
            assert!(!model.description.is_empty());
            assert!(model.min_input_window > 0);
            assert!(model.max_input_window >= model.min_input_window);
        }
    }

    #[test]
    fn every_model_forecasts_a_daily_cycle() {
        let engine = engine();
        let history = daily_cycle(4);
        for name in MODELS {
            let output = engine.forecast(Some(name), &history, 60).unwrap();
            assert_eq!(output.model_name, name);
            assert_eq!(output.predictions.len(), 12, "{name}");
            assert!(output.metrics.mae.is_some(), "{name}");
            assert!(output.predictions.iter().all(|p| p.vehicle_count >= 0.0), "{name}");
        }
    }

    #[test]
    fn automatic_selection_picks_the_lowest_error() {
        let output = engine().forecast(Some(AUTO_MODEL), &daily_cycle(4), 60).unwrap();
        let evaluation = output.evaluation.unwrap();

        assert!(evaluation.auto_selected);
        assert_eq!(evaluation.models.len(), MODELS.len());
        let best = evaluation.models.iter().filter_map(|score| score.mae).fold(f64::INFINITY, f64::min);
        assert_eq!(output.metrics.mae, Some(best));
        // The data is exactly periodic, so the error must be negligible.
        assert!(best < 1.0);
    }

    #[test]
    fn predictions_continue_the_time_grid() {
        let history = daily_cycle(1);
        let output = engine().forecast(Some("moving_avg_v1"), &history, 15).unwrap();
        let end = history.time_at(history.len() - 1);

        let minutes: Vec<i64> = output.predictions.iter().map(|p| (p.time - end).num_minutes()).collect();
        assert_eq!(minutes, vec![5, 10, 15]);
    }

    #[test]
    fn rejects_invalid_input() {
        let engine = engine();
        let history = series(vec![100.0; 20]);
        assert!(matches!(engine.forecast(None, &history, -1), Err(AppError::BadRequest(_))));
        assert!(matches!(engine.forecast(Some("missing"), &history, 10), Err(AppError::ModelNotFound(_))));
        assert!(matches!(
            engine.forecast(None, &series(vec![100.0; 3]), 10),
            Err(AppError::InsufficientData { .. })
        ));

        let mut broken = history;
        broken.values[0] = f64::NAN;
        assert!(matches!(engine.forecast(None, &broken, 10), Err(AppError::BadRequest(_))));
    }

    #[test]
    fn test_config_defaults() {
        let config = crate::config::Config::default();

        assert_eq!(config.server.port, 8080);
        assert_eq!(config.server.host, "0.0.0.0");
        assert!(config.database.url.contains("traffic_data"));
        assert_eq!(config.ml.default_model, AUTO_MODEL);
    }
}
