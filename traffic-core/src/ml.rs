//! ML Engine for traffic forecasting
//! 
//! Supports multiple forecasting models:
//! - ARIMA (via linfa)
//! - Linear Regression (via linfa)
//! - Random Forest (via SmartCore)
//! - Simple statistical models (moving average, exponential smoothing)

use std::collections::HashMap;
use chrono::{Datelike, Timelike, Utc, Duration as ChronoDuration};
use uuid::Uuid;
use ndarray::{Array1, Array2, Axis};
use linfa::prelude::*;
use linfa_linear::LinearRegression;
use smartcore::ensemble::random_forest_regressor::{RandomForestRegressor, RandomForestRegressorParameters};
use smartcore::linalg::basic::matrix::DenseMatrix;
use linfa_preprocessing::linear_scaling::LinearScaler;
use serde::{Serialize, Deserialize};
use tracing::{info, debug};
use crate::config::MlConfig;
use crate::models::ModelType;
use crate::error::{AppError, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForecastInput {
    pub station_id: Uuid,
    pub historical_data: Vec<f64>,
    pub horizon_minutes: i32,
    pub model_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForecastOutput {
    pub predictions: Vec<crate::models::ForecastPrediction>,
    pub metrics: crate::models::ForecastMetrics,
    pub model_name: String,
    pub model_version: String,
}

#[derive(Debug, Clone)]
pub struct ModelInfo {
    pub name: String,
    pub version: String,
    pub description: String,
    pub model_type: ModelType,
    pub supported_horizons: Vec<i32>,
    pub min_input_window: i32,
    pub max_input_window: i32,
    pub requires_gpu: bool,
}

pub struct MlEngine {
    models: HashMap<String, Box<dyn ForecastModel>>,
}

impl MlEngine {
    pub fn new(_config: MlConfig) -> Self {
        let mut engine = Self {
            models: HashMap::new(),
        };
        
        engine.register_default_models();
        engine
    }
    
    fn register_default_models(&mut self) {
        // ARIMA-like model (using linear regression with lag features)
        self.models.insert("arima_v1".to_string(), Box::new(ArimaModel::new()));
        
        // Linear regression with time features
        self.models.insert("linear_v1".to_string(), Box::new(LinearTrendModel::new()));
        
        // Moving average
        self.models.insert("moving_avg_v1".to_string(), Box::new(MovingAverageModel::new(5)));
        
        // Exponential smoothing
        self.models.insert("exp_smoothing_v1".to_string(), Box::new(ExponentialSmoothingModel::new(0.3)));
        
        // Random Forest (if enough data)
        self.models.insert("rf_v1".to_string(), Box::new(RandomForestModel::new()));
        
        info!("Registered {} ML models", self.models.len());
    }
    
    pub fn get_available_models(&self) -> Vec<crate::models::ModelInfo> {
        self.models.values().map(|m| m.info()).collect()
    }
    
    pub async fn predict(&self, input: ForecastInput) -> Result<ForecastOutput> {
        let model = self.models.get(&input.model_name)
            .ok_or_else(|| AppError::ModelNotFound(input.model_name.clone()))?;
        
        debug!("Running forecast with model: {} for station: {}", input.model_name, input.station_id);
        
        let output = model.forecast(&input).await?;
        
        Ok(output)
    }
    
    pub async fn train(&self, model_name: &str, training_data: &[f64], station_id: Uuid) -> Result<crate::models::ModelMetrics> {
        let model = self.models.get(model_name)
            .ok_or_else(|| AppError::ModelNotFound(model_name.to_string()))?;
        
        model.train(training_data, station_id).await
    }
}

/// Trait for forecast models
#[async_trait::async_trait]
pub trait ForecastModel: Send + Sync {
    fn info(&self) -> crate::models::ModelInfo;
    async fn forecast(&self, input: &ForecastInput) -> Result<ForecastOutput>;
    async fn train(&self, data: &[f64], station_id: Uuid) -> Result<crate::models::ModelMetrics>;
}

// ==================== ARIMA-like Model ====================

pub struct ArimaModel {
    order: (usize, usize, usize), // (p, d, q)
}

impl ArimaModel {
    pub fn new() -> Self {
        Self { order: (2, 1, 2) }
    }
    
    fn create_features(&self, data: &[f64]) -> (Array2<f64>, Array1<f64>) {
        let p = self.order.0;
        let n = data.len();
        
        if n <= p {
            return (Array2::zeros((0, p)), Array1::zeros(0));
        }
        
        let mut x = Array2::zeros((n - p, p));
        let mut y = Array1::zeros(n - p);
        
        for i in 0..(n - p) {
            for j in 0..p {
                x[[i, j]] = data[i + j];
            }
            y[i] = data[i + p];
        }
        
        (x, y)
    }
}

#[async_trait::async_trait]
impl ForecastModel for ArimaModel {
    fn info(&self) -> crate::models::ModelInfo {
        crate::models::ModelInfo {
            name: "arima_v1".to_string(),
            version: "1.0".to_string(),
            description: "ARIMA-style autoregressive model using linear regression on lagged values".to_string(),
            model_type: ModelType::Arima,
            supported_horizons: vec![5, 15, 30, 60, 120, 240, 480, 1440],
            min_input_window: 30,
            max_input_window: 10080,
            requires_gpu: false,
            metrics: None,
        }
    }
    
    async fn forecast(&self, input: &ForecastInput) -> Result<ForecastOutput> {
        let data = &input.historical_data;
        let horizon = input.horizon_minutes as usize;
        
        if data.len() < self.order.0 + 5 {
            return Err(AppError::InsufficientData { required: self.order.0 + 5, available: data.len() });
        }
        
        // Create features and train linear regression
        let (x_train, y_train) = self.create_features(data);
        
        if x_train.nrows() == 0 {
            return Err(AppError::InsufficientData { required: self.order.0 + 1, available: data.len() });
        }
        
        // Train model
        let model = LinearRegression::default()
            .fit(&linfa::DatasetBase::new(x_train.view(), y_train.view()))
            .map_err(|e| AppError::MlInference(format!("Training failed: {}", e)))?;
        
        // Generate predictions
        let mut predictions = Vec::with_capacity(horizon);
        let mut last_values: Vec<f64> = data[data.len() - self.order.0..].to_vec();
        let now = Utc::now();
        
        for h in 0..horizon {
            let x = Array1::from(last_values.clone());
            let pred = model.predict(&x.insert_axis(Axis(0)))[0];
            
            // Ensure non-negative
            let pred = pred.max(0.0);
            
            // Simple confidence interval (based on training residuals)
            let residuals: Vec<f64> = (0..y_train.len())
                .map(|i| y_train[i] - model.predict(&x_train.slice(ndarray::s![i, ..]).insert_axis(Axis(0)))[0])
                .collect();
            let std_dev = {
                let mean = residuals.iter().sum::<f64>() / residuals.len() as f64;
                let variance = residuals.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / residuals.len() as f64;
                variance.sqrt().max(1.0)
            };
            
            predictions.push(crate::models::ForecastPrediction {
                time: now + ChronoDuration::minutes((h + 1) as i64),
                vehicle_count: pred,
                confidence_lower: Some((pred - 1.96 * std_dev).max(0.0)),
                confidence_upper: Some(pred + 1.96 * std_dev),
                avg_speed_kmh: None,
                occupancy_percent: None,
            });
            
            // Update last_values for next prediction
            last_values.push(pred);
            last_values.remove(0);
        }
        
        // Calculate metrics on training data
        let train_preds = model.predict(&x_train);
        let mae = (0..y_train.len()).map(|i| (y_train[i] - train_preds[i]).abs()).sum::<f64>() / y_train.len() as f64;
        let rmse = ((0..y_train.len()).map(|i| (y_train[i] - train_preds[i]).powi(2)).sum::<f64>() / y_train.len() as f64).sqrt();
        let mape = (0..y_train.len()).map(|i| if y_train[i] != 0.0 { (y_train[i] - train_preds[i]).abs() / y_train[i] } else { 0.0 }).sum::<f64>() / y_train.len() as f64 * 100.0;
        
        Ok(ForecastOutput {
            predictions,
            metrics: crate::models::ForecastMetrics {
                mae: Some(mae),
                rmse: Some(rmse),
                mape: Some(mape),
                smape: None,
                training_samples: Some(y_train.len() as i64),
                last_trained_at: Some(Utc::now()),
            },
            model_name: "arima_v1".to_string(),
            model_version: "1.0".to_string(),
        })
    }
    
    async fn train(&self, data: &[f64], station_id: Uuid) -> Result<crate::models::ModelMetrics> {
        let input = ForecastInput {
            station_id,
            historical_data: data.to_vec(),
            horizon_minutes: 60,
            model_name: "arima_v1".to_string(),
        };
        
        let output = self.forecast(&input).await?;
        
        Ok(crate::models::ModelMetrics {
            model_name: "arima_v1".to_string(),
            model_version: "1.0".to_string(),
            station_id: Some(station_id),
            evaluation_period_start: Utc::now() - ChronoDuration::days(7),
            evaluation_period_end: Utc::now(),
            mae: output.metrics.mae,
            rmse: output.metrics.rmse,
            mape: output.metrics.mape,
            smape: output.metrics.smape,
            sample_count: output.metrics.training_samples,
            metadata: serde_json::json!({}),
            created_at: Utc::now(),
        })
    }
}

// ==================== Linear Trend Model ====================

pub struct LinearTrendModel;

impl LinearTrendModel {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait::async_trait]
impl ForecastModel for LinearTrendModel {
    fn info(&self) -> crate::models::ModelInfo {
        crate::models::ModelInfo {
            name: "linear_v1".to_string(),
            version: "1.0".to_string(),
            description: "Linear regression with time-based features (hour, day of week, trend)".to_string(),
            model_type: ModelType::LinearRegression,
            supported_horizons: vec![15, 30, 60, 120, 240, 480, 1440],
            min_input_window: 60,
            max_input_window: 10080,
            requires_gpu: false,
            metrics: None,
        }
    }
    
    async fn forecast(&self, input: &ForecastInput) -> Result<ForecastOutput> {
        let data = &input.historical_data;
        let horizon = input.horizon_minutes as usize;
        let n = data.len();
        
        if n < 10 {
            return Err(AppError::InsufficientData { required: 10, available: n });
        }
        
        // Create time features
        let mut x = Array2::zeros((n, 4)); // trend, hour_sin, hour_cos, dow_sin
        let y = Array1::from_vec(data.to_vec());
        
        let now = Utc::now();
        let start_time = now - ChronoDuration::minutes(n as i64);
        
        for i in 0..n {
            let t = start_time + ChronoDuration::minutes(i as i64);
            x[[i, 0]] = i as f64; // trend
            x[[i, 1]] = (t.hour() as f64 * 2.0 * std::f64::consts::PI / 24.0).sin(); // hour sin
            x[[i, 2]] = (t.hour() as f64 * 2.0 * std::f64::consts::PI / 24.0).cos(); // hour cos
            x[[i, 3]] = (t.weekday().number_from_monday() as f64 * 2.0 * std::f64::consts::PI / 7.0).sin(); // dow sin
        }
        
        // Standardize features
        let dataset = Dataset::new(x, y.clone());
        let scaler = LinearScaler::standard().fit(&dataset)
            .map_err(|e| AppError::MlInference(format!("Scaler fit failed: {}", e)))?;
        let scaled = scaler.transform(dataset);

        // Train model
        let model = LinearRegression::default()
            .fit(&scaled)
            .map_err(|e| AppError::MlInference(format!("Training failed: {}", e)))?;
        
        // Generate predictions
        let mut predictions = Vec::with_capacity(horizon);
        
        for h in 0..horizon {
            let future_time = now + ChronoDuration::minutes((h + 1) as i64);
            let mut x_future = Array1::zeros(4);
            x_future[0] = (n + h) as f64;
            x_future[1] = (future_time.hour() as f64 * 2.0 * std::f64::consts::PI / 24.0).sin();
            x_future[2] = (future_time.hour() as f64 * 2.0 * std::f64::consts::PI / 24.0).cos();
            x_future[3] = (future_time.weekday().number_from_monday() as f64 * 2.0 * std::f64::consts::PI / 7.0).sin();
            
            let x_scaled = scaler.transform(x_future.insert_axis(Axis(0)));
            
            let pred = model.predict(&x_scaled)[0].max(0.0);
            
            predictions.push(crate::models::ForecastPrediction {
                time: future_time,
                vehicle_count: pred,
                confidence_lower: Some(pred * 0.8),
                confidence_upper: Some(pred * 1.2),
                avg_speed_kmh: None,
                occupancy_percent: None,
            });
        }
        
        // Metrics
        let train_preds = model.predict(scaled.records());
        let mae = (0..n).map(|i| (y[i] - train_preds[i]).abs()).sum::<f64>() / n as f64;
        let rmse = ((0..n).map(|i| (y[i] - train_preds[i]).powi(2)).sum::<f64>() / n as f64).sqrt();
        
        Ok(ForecastOutput {
            predictions,
            metrics: crate::models::ForecastMetrics {
                mae: Some(mae),
                rmse: Some(rmse),
                mape: None,
                smape: None,
                training_samples: Some(n as i64),
                last_trained_at: Some(Utc::now()),
            },
            model_name: "linear_v1".to_string(),
            model_version: "1.0".to_string(),
        })
    }
    
    async fn train(&self, data: &[f64], station_id: Uuid) -> Result<crate::models::ModelMetrics> {
        let input = ForecastInput {
            station_id,
            historical_data: data.to_vec(),
            horizon_minutes: 60,
            model_name: "linear_v1".to_string(),
        };
        
        let output = self.forecast(&input).await?;
        
        Ok(crate::models::ModelMetrics {
            model_name: "linear_v1".to_string(),
            model_version: "1.0".to_string(),
            station_id: Some(station_id),
            evaluation_period_start: Utc::now() - ChronoDuration::days(7),
            evaluation_period_end: Utc::now(),
            mae: output.metrics.mae,
            rmse: output.metrics.rmse,
            mape: output.metrics.mape,
            smape: output.metrics.smape,
            sample_count: output.metrics.training_samples,
            metadata: serde_json::json!({}),
            created_at: Utc::now(),
        })
    }
}

// ==================== Moving Average Model ====================

pub struct MovingAverageModel {
    window: usize,
}

impl MovingAverageModel {
    pub fn new(window: usize) -> Self {
        Self { window }
    }
}

#[async_trait::async_trait]
impl ForecastModel for MovingAverageModel {
    fn info(&self) -> crate::models::ModelInfo {
        crate::models::ModelInfo {
            name: "moving_avg_v1".to_string(),
            version: "1.0".to_string(),
            description: format!("Simple moving average with window of {}", self.window),
            model_type: ModelType::LinearRegression,
            supported_horizons: vec![5, 15, 30, 60, 120],
            min_input_window: self.window as i32 + 5,
            max_input_window: 1440,
            requires_gpu: false,
            metrics: None,
        }
    }
    
    async fn forecast(&self, input: &ForecastInput) -> Result<ForecastOutput> {
        let data = &input.historical_data;
        let horizon = input.horizon_minutes as usize;
        
        if data.len() < self.window {
            return Err(AppError::InsufficientData { required: self.window, available: data.len() });
        }
        
        // Calculate moving average
        let window_data = &data[data.len() - self.window..];
        let avg = window_data.iter().sum::<f64>() / self.window as f64;
        
        // Calculate std for confidence
        let variance = window_data.iter().map(|v| (v - avg).powi(2)).sum::<f64>() / self.window as f64;
        let std_dev = variance.sqrt().max(1.0);
        
        let mut predictions = Vec::with_capacity(horizon);
        let now = Utc::now();
        
        for h in 0..horizon {
            predictions.push(crate::models::ForecastPrediction {
                time: now + ChronoDuration::minutes((h + 1) as i64),
                vehicle_count: avg,
                confidence_lower: Some((avg - 1.96 * std_dev).max(0.0)),
                confidence_upper: Some(avg + 1.96 * std_dev),
                avg_speed_kmh: None,
                occupancy_percent: None,
            });
        }
        
        // In-sample metrics
        let mut mae_sum = 0.0;
        let mut count = 0;
        for i in self.window..data.len() {
            let window = &data[i - self.window..i];
            let pred = window.iter().sum::<f64>() / self.window as f64;
            mae_sum += (data[i] - pred).abs();
            count += 1;
        }
        
        let mae = if count > 0 { mae_sum / count as f64 } else { 0.0 };
        
        Ok(ForecastOutput {
            predictions,
            metrics: crate::models::ForecastMetrics {
                mae: Some(mae),
                rmse: None,
                mape: None,
                smape: None,
                training_samples: Some(count as i64),
                last_trained_at: Some(Utc::now()),
            },
            model_name: "moving_avg_v1".to_string(),
            model_version: "1.0".to_string(),
        })
    }
    
    async fn train(&self, data: &[f64], station_id: Uuid) -> Result<crate::models::ModelMetrics> {
        let input = ForecastInput {
            station_id,
            historical_data: data.to_vec(),
            horizon_minutes: 60,
            model_name: "moving_avg_v1".to_string(),
        };
        
        let output = self.forecast(&input).await?;
        
        Ok(crate::models::ModelMetrics {
            model_name: "moving_avg_v1".to_string(),
            model_version: "1.0".to_string(),
            station_id: Some(station_id),
            evaluation_period_start: Utc::now() - ChronoDuration::days(7),
            evaluation_period_end: Utc::now(),
            mae: output.metrics.mae,
            rmse: output.metrics.rmse,
            mape: output.metrics.mape,
            smape: output.metrics.smape,
            sample_count: output.metrics.training_samples,
            metadata: serde_json::json!({}),
            created_at: Utc::now(),
        })
    }
}

// ==================== Exponential Smoothing Model ====================

pub struct ExponentialSmoothingModel {
    alpha: f64,
}

impl ExponentialSmoothingModel {
    pub fn new(alpha: f64) -> Self {
        Self { alpha: alpha.clamp(0.0, 1.0) }
    }
}

#[async_trait::async_trait]
impl ForecastModel for ExponentialSmoothingModel {
    fn info(&self) -> crate::models::ModelInfo {
        crate::models::ModelInfo {
            name: "exp_smoothing_v1".to_string(),
            version: "1.0".to_string(),
            description: format!("Simple exponential smoothing with alpha={}", self.alpha),
            model_type: ModelType::LinearRegression,
            supported_horizons: vec![5, 15, 30, 60, 120, 240],
            min_input_window: 5,
            max_input_window: 1440,
            requires_gpu: false,
            metrics: None,
        }
    }
    
    async fn forecast(&self, input: &ForecastInput) -> Result<ForecastOutput> {
        let data = &input.historical_data;
        let horizon = input.horizon_minutes as usize;
        
        if data.is_empty() {
            return Err(AppError::InsufficientData { required: 1, available: 0 });
        }
        
        // Simple exponential smoothing
        let mut smoothed = data[0];
        let mut errors = Vec::new();
        
        for &value in data.iter().skip(1) {
            let prev_smoothed = smoothed;
            smoothed = self.alpha * value + (1.0 - self.alpha) * smoothed;
            errors.push((value - prev_smoothed).abs());
        }
        
        let mae = if !errors.is_empty() { errors.iter().sum::<f64>() / errors.len() as f64 } else { 0.0 };
        let std_dev = {
            let mean_err = errors.iter().sum::<f64>() / errors.len().max(1) as f64;
            let var = errors.iter().map(|e| (e - mean_err).powi(2)).sum::<f64>() / errors.len().max(1) as f64;
            var.sqrt().max(1.0)
        };
        
        let mut predictions = Vec::with_capacity(horizon);
        let now = Utc::now();
        
        for h in 0..horizon {
            predictions.push(crate::models::ForecastPrediction {
                time: now + ChronoDuration::minutes((h + 1) as i64),
                vehicle_count: smoothed.max(0.0),
                confidence_lower: Some((smoothed - 1.96 * std_dev).max(0.0)),
                confidence_upper: Some(smoothed + 1.96 * std_dev),
                avg_speed_kmh: None,
                occupancy_percent: None,
            });
        }
        
        Ok(ForecastOutput {
            predictions,
            metrics: crate::models::ForecastMetrics {
                mae: Some(mae),
                rmse: None,
                mape: None,
                smape: None,
                training_samples: Some(data.len() as i64),
                last_trained_at: Some(Utc::now()),
            },
            model_name: "exp_smoothing_v1".to_string(),
            model_version: "1.0".to_string(),
        })
    }
    
    async fn train(&self, data: &[f64], station_id: Uuid) -> Result<crate::models::ModelMetrics> {
        let input = ForecastInput {
            station_id,
            historical_data: data.to_vec(),
            horizon_minutes: 60,
            model_name: "exp_smoothing_v1".to_string(),
        };
        
        let output = self.forecast(&input).await?;
        
        Ok(crate::models::ModelMetrics {
            model_name: "exp_smoothing_v1".to_string(),
            model_version: "1.0".to_string(),
            station_id: Some(station_id),
            evaluation_period_start: Utc::now() - ChronoDuration::days(7),
            evaluation_period_end: Utc::now(),
            mae: output.metrics.mae,
            rmse: output.metrics.rmse,
            mape: output.metrics.mape,
            smape: output.metrics.smape,
            sample_count: output.metrics.training_samples,
            metadata: serde_json::json!({}),
            created_at: Utc::now(),
        })
    }
}

// ==================== Random Forest Model ====================

pub struct RandomForestModel {
    n_trees: usize,
    max_depth: u16,
}

impl RandomForestModel {
    pub fn new() -> Self {
        Self {
            n_trees: 100,
            max_depth: 10,
        }
    }
}

#[async_trait::async_trait]
impl ForecastModel for RandomForestModel {
    fn info(&self) -> crate::models::ModelInfo {
        crate::models::ModelInfo {
            name: "rf_v1".to_string(),
            version: "1.0".to_string(),
            description: "Random Forest regressor with lag features".to_string(),
            model_type: ModelType::RandomForest,
            supported_horizons: vec![15, 30, 60, 120, 240, 480, 1440],
            min_input_window: 50,
            max_input_window: 10080,
            requires_gpu: false,
            metrics: None,
        }
    }
    
    async fn forecast(&self, input: &ForecastInput) -> Result<ForecastOutput> {
        let data = &input.historical_data;
        let horizon = input.horizon_minutes as usize;
        let n = data.len();
        let lag = 5; // Use 5 lags
        
        if n < lag + 10 {
            return Err(AppError::InsufficientData { required: lag + 10, available: n });
        }
        
        let features = DenseMatrix::new(n - lag, lag, data.windows(lag).take(n - lag).flatten().copied().collect(), false)
            .map_err(|e| AppError::MlInference(format!("RF features: {}", e)))?;
        let y = data[lag..].to_vec();
        let params = RandomForestRegressorParameters::default()
            .with_n_trees(self.n_trees)
            .with_max_depth(self.max_depth)
            .with_min_samples_leaf(5)
            .with_seed(0);
        let model = RandomForestRegressor::fit(&features, &y, params)
            .map_err(|e| AppError::MlInference(format!("RF training failed: {}", e)))?;

        // Generate predictions
        let mut predictions = Vec::with_capacity(horizon);
        let mut last_values: Vec<f64> = data[data.len() - lag..].to_vec();
        let now = Utc::now();
        
        for h in 0..horizon {
            let x = DenseMatrix::new(1, lag, last_values.clone(), false)
                .map_err(|e| AppError::MlInference(format!("RF features: {}", e)))?;
            let pred = model.predict(&x)
                .map_err(|e| AppError::MlInference(format!("RF prediction failed: {}", e)))?[0].max(0.0);
            
            predictions.push(crate::models::ForecastPrediction {
                time: now + ChronoDuration::minutes((h + 1) as i64),
                vehicle_count: pred,
                confidence_lower: Some(pred * 0.7),
                confidence_upper: Some(pred * 1.3),
                avg_speed_kmh: None,
                occupancy_percent: None,
            });
            
            last_values.push(pred);
            last_values.remove(0);
        }
        
        // Metrics
        let train_preds = model.predict(&features)
            .map_err(|e| AppError::MlInference(format!("RF prediction failed: {}", e)))?;
        let mae = (0..y.len()).map(|i| (y[i] - train_preds[i]).abs()).sum::<f64>() / y.len() as f64;
        let rmse = ((0..y.len()).map(|i| (y[i] - train_preds[i]).powi(2)).sum::<f64>() / y.len() as f64).sqrt();
        
        Ok(ForecastOutput {
            predictions,
            metrics: crate::models::ForecastMetrics {
                mae: Some(mae),
                rmse: Some(rmse),
                mape: None,
                smape: None,
                training_samples: Some(y.len() as i64),
                last_trained_at: Some(Utc::now()),
            },
            model_name: "rf_v1".to_string(),
            model_version: "1.0".to_string(),
        })
    }
    
    async fn train(&self, data: &[f64], station_id: Uuid) -> Result<crate::models::ModelMetrics> {
        let input = ForecastInput {
            station_id,
            historical_data: data.to_vec(),
            horizon_minutes: 60,
            model_name: "rf_v1".to_string(),
        };
        
        let output = self.forecast(&input).await?;
        
        Ok(crate::models::ModelMetrics {
            model_name: "rf_v1".to_string(),
            model_version: "1.0".to_string(),
            station_id: Some(station_id),
            evaluation_period_start: Utc::now() - ChronoDuration::days(7),
            evaluation_period_end: Utc::now(),
            mae: output.metrics.mae,
            rmse: output.metrics.rmse,
            mape: output.metrics.mape,
            smape: output.metrics.smape,
            sample_count: output.metrics.training_samples,
            metadata: serde_json::json!({}),
            created_at: Utc::now(),
        })
    }
}