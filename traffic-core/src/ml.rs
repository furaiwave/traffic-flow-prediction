//! Forecasting engine for traffic flow
//!
//! Every model works on a regular [`TimeSeries`] and produces a multi-step point forecast.
//! The engine scores models on held-out data (rolling-origin backtest over the requested
//! horizon), can pick the most accurate one automatically, and derives prediction intervals
//! from the backtest error.
//!
//! Models:
//! - seasonal naive (baseline)
//! - ARIMA(2,1,2) and seasonal ARIMA, estimated with the Hannan-Rissanen procedure
//! - linear regression on trend and daily/weekly Fourier harmonics
//! - moving average, Holt-Winters exponential smoothing
//! - random forest on lagged and seasonal features (SmartCore)

use std::collections::HashMap;
use std::f64::consts::PI;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use smartcore::ensemble::random_forest_regressor::{RandomForestRegressor, RandomForestRegressorParameters};
use smartcore::linalg::basic::matrix::DenseMatrix;
use tracing::{debug, info};
use crate::config::MlConfig;
use crate::error::{AppError, Result};
use crate::models::{ForecastMetrics, ForecastPrediction, ModelInfo, ModelType};
use crate::timeseries::TimeSeries;

/// Pseudo model name: evaluate every model and use the most accurate one.
pub const AUTO_MODEL: &str = "auto";
pub const MODEL_VERSION: &str = "2.0";
pub const MIN_POINTS: usize = 10;
pub const MAX_INPUT_WINDOW_MINUTES: i32 = 129_600; // 90 days

const BACKTEST_FOLDS: usize = 3;
const MAX_BACKTEST_POINTS: usize = 600;
const HORIZONS: [i32; 8] = [5, 15, 30, 60, 120, 240, 480, 1440];

/// Accuracy of one model on held-out data.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelScore {
    pub model_name: String,
    pub mae: Option<f64>,
    pub rmse: Option<f64>,
    pub mape: Option<f64>,
    pub smape: Option<f64>,
    pub samples: usize,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestPoint {
    pub time: DateTime<Utc>,
    pub actual: f64,
    pub predicted: f64,
}

/// How the reported accuracy was measured.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForecastEvaluation {
    pub method: String,
    pub folds: usize,
    pub test_points_per_fold: usize,
    pub step_minutes: i64,
    pub holdout_start: DateTime<Utc>,
    pub holdout_end: DateTime<Utc>,
    pub auto_selected: bool,
    pub models: Vec<ModelScore>,
    /// Held-out actual values against the forecasts of the model that was used.
    pub backtest: Vec<BacktestPoint>,
}

#[derive(Debug, Clone)]
pub struct ForecastOutput {
    pub predictions: Vec<ForecastPrediction>,
    pub metrics: ForecastMetrics,
    pub model_name: String,
    pub model_version: String,
    pub evaluation: Option<ForecastEvaluation>,
}

/// A forecasting model: fit on `series`, predict the `steps` values that follow it.
pub trait ForecastModel: Send + Sync {
    fn info(&self) -> ModelInfo;
    fn forecast(&self, series: &TimeSeries, steps: usize) -> Result<Vec<f64>>;
}

pub struct MlEngine {
    models: HashMap<String, Box<dyn ForecastModel>>,
}

struct Backtest {
    score: ModelScore,
    points: Vec<BacktestPoint>,
}

impl MlEngine {
    pub fn new(_config: MlConfig) -> Self {
        let models: Vec<Box<dyn ForecastModel>> = vec![
            Box::new(SeasonalNaiveModel),
            Box::new(ArimaModel),
            Box::new(SarimaModel),
            Box::new(LinearTrendModel),
            Box::new(MovingAverageModel::new(5)),
            Box::new(ExponentialSmoothingModel),
            Box::new(RandomForestModel::new()),
        ];
        let models: HashMap<_, _> = models.into_iter().map(|model| (model.info().name, model)).collect();
        info!("Registered {} ML models", models.len());
        Self { models }
    }

    pub fn get_available_models(&self) -> Vec<ModelInfo> {
        let mut models: Vec<_> = self.models.values().map(|model| model.info()).collect();
        models.sort_unstable_by(|left, right| left.name.cmp(&right.name));
        models
    }

    pub fn has_model(&self, name: &str) -> bool {
        name == AUTO_MODEL || self.models.contains_key(name)
    }

    /// Point forecast of one model without the backtest. Used for offline experiments.
    pub fn predict_with(&self, name: &str, series: &TimeSeries, steps: usize) -> Result<Vec<f64>> {
        let model = self.models.get(name).ok_or_else(|| AppError::ModelNotFound(name.to_string()))?;
        sanitize(model.forecast(series, steps)?, steps)
    }

    /// Forecasts `horizon_minutes` past the end of `series`.
    ///
    /// With `requested` set to `None` or [`AUTO_MODEL`] all models are backtested and the one with
    /// the lowest mean absolute error is used. This is CPU-bound; call it from a blocking task.
    pub fn forecast(&self, requested: Option<&str>, series: &TimeSeries, horizon_minutes: i32) -> Result<ForecastOutput> {
        if !(5..=1440).contains(&horizon_minutes) {
            return Err(AppError::BadRequest("Forecast horizon must be between 5 and 1440 minutes".into()));
        }
        if series.values.iter().any(|value| !value.is_finite() || *value < 0.0) {
            return Err(AppError::BadRequest("Historical vehicle counts must be finite and nonnegative".into()));
        }
        let auto = requested.map_or(true, |name| name == AUTO_MODEL);
        if let Some(name) = requested.filter(|_| !auto) {
            if !self.models.contains_key(name) {
                return Err(AppError::ModelNotFound(name.to_string()));
            }
        }
        let n = series.len();
        if n < MIN_POINTS {
            return Err(AppError::InsufficientData { required: MIN_POINTS, available: n });
        }

        let steps = ((horizon_minutes as f64 / series.step_minutes as f64).ceil() as usize).max(1);
        let test_len = steps.min((n / 4).max(1));
        let folds = ((n / 2) / test_len).clamp(1, BACKTEST_FOLDS);

        let mut candidates: Vec<&str> = match requested.filter(|_| !auto) {
            Some(name) => vec![name],
            None => self.models.keys().map(String::as_str).collect(),
        };
        candidates.sort_unstable();

        let backtests: Vec<Backtest> = std::thread::scope(|scope| {
            let handles: Vec<_> = candidates
                .iter()
                .map(|name| scope.spawn(move || self.backtest(name, series, test_len, folds)))
                .collect();
            handles
                .into_iter()
                .zip(&candidates)
                .map(|(handle, name)| {
                    handle.join().unwrap_or_else(|_| Backtest {
                        score: failed_score(name, "model evaluation crashed".into()),
                        points: Vec::new(),
                    })
                })
                .collect()
        });

        let chosen = backtests
            .iter()
            .filter(|backtest| backtest.score.mae.is_some())
            .min_by(|left, right| {
                left.score.mae.partial_cmp(&right.score.mae).unwrap_or(std::cmp::Ordering::Equal)
            })
            .or(backtests.first())
            .ok_or_else(|| AppError::MlInference("No forecasting models are registered".into()))?;
        let model_name = chosen.score.model_name.clone();
        debug!("Forecasting {} steps of {} min with model {}", steps, series.step_minutes, model_name);

        let model = self.models.get(&model_name).ok_or_else(|| AppError::ModelNotFound(model_name.clone()))?;
        let values = sanitize(model.forecast(series, steps)?, steps)?;

        let end = series.time_at(n - 1);
        let sigma = chosen.score.rmse;
        let predictions = values
            .iter()
            .enumerate()
            .map(|(i, value)| ForecastPrediction {
                time: end + Duration::minutes(series.step_minutes * (i as i64 + 1)),
                vehicle_count: *value,
                confidence_lower: sigma.map(|sigma| (value - 1.96 * sigma).max(0.0)),
                confidence_upper: sigma.map(|sigma| value + 1.96 * sigma),
                avg_speed_kmh: None,
                occupancy_percent: None,
            })
            .collect();

        let holdout = folds * test_len;
        Ok(ForecastOutput {
            predictions,
            metrics: ForecastMetrics {
                mae: chosen.score.mae,
                rmse: chosen.score.rmse,
                mape: chosen.score.mape,
                smape: chosen.score.smape,
                training_samples: Some(n as i64),
                last_trained_at: Some(Utc::now()),
            },
            model_name,
            model_version: MODEL_VERSION.to_string(),
            evaluation: Some(ForecastEvaluation {
                method: "rolling_origin_backtest".to_string(),
                folds,
                test_points_per_fold: test_len,
                step_minutes: series.step_minutes,
                holdout_start: series.time_at(n - holdout),
                holdout_end: end,
                auto_selected: auto,
                backtest: chosen.points.iter().rev().take(MAX_BACKTEST_POINTS).rev().cloned().collect(),
                models: backtests.into_iter().map(|backtest| backtest.score).collect(),
            }),
        })
    }

    /// Repeatedly cuts the last `test_len` points off the series, forecasts them from the
    /// remaining history and compares with what was actually observed.
    fn backtest(&self, name: &str, series: &TimeSeries, test_len: usize, folds: usize) -> Backtest {
        let n = series.len();
        let mut actual = Vec::with_capacity(folds * test_len);
        let mut predicted = Vec::with_capacity(folds * test_len);
        let result = self.models.get(name).ok_or_else(|| AppError::ModelNotFound(name.to_string())).and_then(|model| {
            for fold in (1..=folds).rev() {
                let train_len = n - fold * test_len;
                let forecast = sanitize(model.forecast(&series.head(train_len), test_len)?, test_len)?;
                actual.extend_from_slice(&series.values[train_len..train_len + test_len]);
                predicted.extend(forecast);
            }
            Ok(())
        });
        if let Err(error) = result {
            return Backtest { score: failed_score(name, error.to_string()), points: Vec::new() };
        }

        let first = n - folds * test_len;
        let points = actual
            .iter()
            .zip(&predicted)
            .enumerate()
            .map(|(i, (actual, predicted))| BacktestPoint {
                time: series.time_at(first + i),
                actual: *actual,
                predicted: *predicted,
            })
            .collect();
        let (mae, rmse, mape, smape) = error_metrics(&actual, &predicted);
        Backtest {
            score: ModelScore {
                model_name: name.to_string(),
                mae: Some(mae),
                rmse: Some(rmse),
                mape,
                smape: Some(smape),
                samples: actual.len(),
                error: None,
            },
            points,
        }
    }
}

fn failed_score(name: &str, error: String) -> ModelScore {
    ModelScore { model_name: name.to_string(), mae: None, rmse: None, mape: None, smape: None, samples: 0, error: Some(error) }
}

fn sanitize(values: Vec<f64>, steps: usize) -> Result<Vec<f64>> {
    if values.len() != steps || values.iter().any(|value| !value.is_finite()) {
        return Err(AppError::MlInference("Model produced an invalid forecast".into()));
    }
    Ok(values.into_iter().map(|value| value.max(0.0)).collect())
}

/// MAE, RMSE, MAPE (undefined when every actual value is zero) and sMAPE, the last two in percent.
pub fn error_metrics(actual: &[f64], predicted: &[f64]) -> (f64, f64, Option<f64>, f64) {
    let n = actual.len().max(1) as f64;
    let (mut abs_sum, mut sq_sum, mut ape_sum, mut ape_count, mut sape_sum) = (0.0, 0.0, 0.0, 0usize, 0.0);
    for (actual, predicted) in actual.iter().zip(predicted) {
        let error = (actual - predicted).abs();
        abs_sum += error;
        sq_sum += error * error;
        if *actual != 0.0 {
            ape_sum += error / actual.abs();
            ape_count += 1;
        }
        let scale = actual.abs() + predicted.abs();
        if scale > 0.0 {
            sape_sum += 2.0 * error / scale;
        }
    }
    let mape = (ape_count > 0).then(|| ape_sum / ape_count as f64 * 100.0);
    (abs_sum / n, (sq_sum / n).sqrt(), mape, sape_sum / n * 100.0)
}

fn model_info(name: &str, description: &str, model_type: ModelType, min_input_window: i32) -> ModelInfo {
    ModelInfo {
        name: name.to_string(),
        version: MODEL_VERSION.to_string(),
        description: description.to_string(),
        model_type,
        supported_horizons: HORIZONS.to_vec(),
        min_input_window,
        max_input_window: MAX_INPUT_WINDOW_MINUTES,
        requires_gpu: false,
        metrics: None,
    }
}

/// Longest seasonal period (a week, else a day) that the history covers `cycles` times.
fn seasonal_period(series: &TimeSeries, len: usize, cycles: usize) -> Option<usize> {
    let day = series.steps_per_day();
    if day < 2 {
        return None;
    }
    [7 * day, day].into_iter().find(|period| len >= cycles * period)
}

/// Least squares with a tiny ridge term, so that collinear or constant features stay solvable.
fn least_squares(rows: &[Vec<f64>], targets: &[f64]) -> Option<Vec<f64>> {
    let width = rows.first()?.len();
    let mut system = vec![vec![0.0; width + 1]; width];
    for (row, target) in rows.iter().zip(targets) {
        for i in 0..width {
            for j in i..width {
                system[i][j] += row[i] * row[j];
            }
            system[i][width] += row[i] * target;
        }
    }
    let trace: f64 = (0..width).map(|i| system[i][i]).sum();
    let ridge = 1e-8 * trace / width as f64 + 1e-12;
    for i in 0..width {
        system[i][i] += ridge;
        for j in 0..i {
            system[i][j] = system[j][i];
        }
    }

    for column in 0..width {
        let pivot = (column..width).max_by(|a, b| {
            system[*a][column].abs().partial_cmp(&system[*b][column].abs()).unwrap_or(std::cmp::Ordering::Equal)
        })?;
        if system[pivot][column].abs() < 1e-300 {
            return None;
        }
        system.swap(column, pivot);
        for row in column + 1..width {
            let factor = system[row][column] / system[column][column];
            for k in column..=width {
                system[row][k] -= factor * system[column][k];
            }
        }
    }
    let mut solution = vec![0.0; width];
    for row in (0..width).rev() {
        let tail: f64 = (row + 1..width).map(|k| system[row][k] * solution[k]).sum();
        solution[row] = (system[row][width] - tail) / system[row][row];
    }
    solution.iter().all(|value| value.is_finite()).then_some(solution)
}

// ==================== Seasonal naive ====================

/// Repeats the value observed one season (a week, else a day) earlier.
pub struct SeasonalNaiveModel;

impl ForecastModel for SeasonalNaiveModel {
    fn info(&self) -> ModelInfo {
        model_info(
            "seasonal_naive_v1",
            "Seasonal naive baseline: repeats the value from the same time one week (or one day) earlier",
            ModelType::SeasonalNaive,
            10,
        )
    }

    fn forecast(&self, series: &TimeSeries, steps: usize) -> Result<Vec<f64>> {
        let n = series.len();
        if n == 0 {
            return Err(AppError::InsufficientData { required: 1, available: 0 });
        }
        let period = seasonal_period(series, n, 1).unwrap_or(1);
        let mut extended = series.values.clone();
        for _ in 0..steps {
            extended.push(extended[extended.len() - period]);
        }
        Ok(extended.split_off(n))
    }
}

// ==================== ARIMA ====================

const AR_ORDER: usize = 2;
const MA_ORDER: usize = 2;

/// ARMA(p, q) forecast of a zero-mean series, estimated with the Hannan-Rissanen procedure:
/// a long autoregression supplies the innovations, then the series is regressed on its own
/// lags and on the lagged innovations.
fn arma_forecast(series: &[f64], steps: usize) -> Vec<f64> {
    let n = series.len();
    let long_order = (n / 10).clamp(AR_ORDER + MA_ORDER, 24);
    let start = long_order + MA_ORDER;
    let fit = (n >= start + 20).then(|| {
        let rows: Vec<Vec<f64>> = (long_order..n).map(|t| (1..=long_order).map(|lag| series[t - lag]).collect()).collect();
        let long_ar = least_squares(&rows, &series[long_order..])?;
        let mut innovations = vec![0.0; n];
        for t in long_order..n {
            innovations[t] = series[t] - (1..=long_order).map(|lag| long_ar[lag - 1] * series[t - lag]).sum::<f64>();
        }

        let rows: Vec<Vec<f64>> = (start..n)
            .map(|t| {
                (1..=AR_ORDER).map(|lag| series[t - lag]).chain((1..=MA_ORDER).map(|lag| innovations[t - lag])).collect()
            })
            .collect();
        Some((least_squares(&rows, &series[start..])?, innovations))
    });
    let Some(Some((coefficients, mut innovations))) = fit else {
        return vec![0.0; steps];
    };

    let bound = series.iter().fold(0.0f64, |max, value| max.max(value.abs()));
    let mut extended = series.to_vec();
    for _ in 0..steps {
        let t = extended.len();
        let ar: f64 = (1..=AR_ORDER).map(|lag| coefficients[lag - 1] * extended[t - lag]).sum();
        let ma: f64 = (1..=MA_ORDER).map(|lag| coefficients[AR_ORDER + lag - 1] * innovations[t - lag]).sum();
        extended.push((ar + ma).clamp(-bound, bound));
        innovations.push(0.0);
    }
    extended.split_off(n)
}

/// ARIMA(2,1,2): ARMA(2,2) on the first differences.
pub struct ArimaModel;

impl ForecastModel for ArimaModel {
    fn info(&self) -> ModelInfo {
        model_info(
            "arima_v1",
            "ARIMA(2,1,2) estimated with the Hannan-Rissanen procedure",
            ModelType::Arima,
            30,
        )
    }

    fn forecast(&self, series: &TimeSeries, steps: usize) -> Result<Vec<f64>> {
        let values = &series.values;
        if values.len() < 30 {
            return Err(AppError::InsufficientData { required: 30, available: values.len() });
        }
        let differences: Vec<f64> = values.windows(2).map(|pair| pair[1] - pair[0]).collect();
        let mut level = values[values.len() - 1];
        Ok(arma_forecast(&differences, steps)
            .into_iter()
            .map(|difference| {
                level += difference;
                level
            })
            .collect())
    }
}

/// Seasonal ARIMA(2,0,2)(0,1,0)s: ARMA(2,2) on the seasonal differences, s being a week or a day.
pub struct SarimaModel;

impl ForecastModel for SarimaModel {
    fn info(&self) -> ModelInfo {
        model_info(
            "sarima_v1",
            "Seasonal ARIMA(2,0,2)(0,1,0): ARMA on differences against the previous week (or day)",
            ModelType::Sarima,
            2880,
        )
    }

    fn forecast(&self, series: &TimeSeries, steps: usize) -> Result<Vec<f64>> {
        let values = &series.values;
        let n = values.len();
        let day = series.steps_per_day();
        let period = [7 * day, day]
            .into_iter()
            .find(|period| day >= 2 && n >= 2 * period + 40)
            .ok_or(AppError::InsufficientData { required: 2 * day + 40, available: n })?;

        let differences: Vec<f64> = (period..n).map(|t| values[t] - values[t - period]).collect();
        let mut extended = values.clone();
        for difference in arma_forecast(&differences, steps) {
            extended.push(extended[extended.len() - period] + difference);
        }
        Ok(extended.split_off(n))
    }
}

// ==================== Linear regression ====================

/// Linear trend plus daily and weekly Fourier harmonics computed from the real timestamps.
pub struct LinearTrendModel;

impl LinearTrendModel {
    fn features(time: DateTime<Utc>, position: f64, daily: usize, weekly: usize) -> Vec<f64> {
        let minutes = time.timestamp().div_euclid(60) as f64;
        let mut row = vec![1.0, position];
        for (period, harmonics) in [(1440.0, daily), (10080.0, weekly)] {
            for k in 1..=harmonics {
                let angle = 2.0 * PI * k as f64 * minutes / period;
                row.push(angle.sin());
                row.push(angle.cos());
            }
        }
        row
    }
}

impl ForecastModel for LinearTrendModel {
    fn info(&self) -> ModelInfo {
        model_info(
            "linear_v1",
            "Linear regression on trend with daily and weekly Fourier harmonics",
            ModelType::LinearRegression,
            60,
        )
    }

    fn forecast(&self, series: &TimeSeries, steps: usize) -> Result<Vec<f64>> {
        let n = series.len();
        if n < MIN_POINTS {
            return Err(AppError::InsufficientData { required: MIN_POINTS, available: n });
        }
        let day = series.steps_per_day();
        let daily = if day < 8 { 0 } else if n >= 2 * day { 3 } else if n >= day { 1 } else { 0 };
        let weekly = if day >= 2 && n >= 14 * day { 2 } else { 0 };

        let row = |index: usize| Self::features(series.time_at(index), index as f64 / n as f64, daily, weekly);
        let rows: Vec<Vec<f64>> = (0..n).map(row).collect();
        let coefficients = least_squares(&rows, &series.values)
            .ok_or_else(|| AppError::MlInference("Linear regression could not be fitted".into()))?;

        Ok((n..n + steps)
            .map(|index| row(index).iter().zip(&coefficients).map(|(x, c)| x * c).sum())
            .collect())
    }
}

// ==================== Moving average ====================

/// Mean of the most recent observations, held constant over the horizon.
pub struct MovingAverageModel {
    window: usize,
}

impl MovingAverageModel {
    pub fn new(window: usize) -> Self {
        Self { window: window.max(1) }
    }
}

impl ForecastModel for MovingAverageModel {
    fn info(&self) -> ModelInfo {
        model_info(
            "moving_avg_v1",
            &format!("Moving average of the last {} observations (flat forecast)", self.window),
            ModelType::MovingAverage,
            10,
        )
    }

    fn forecast(&self, series: &TimeSeries, steps: usize) -> Result<Vec<f64>> {
        let values = &series.values;
        if values.len() < self.window {
            return Err(AppError::InsufficientData { required: self.window, available: values.len() });
        }
        let mean = values[values.len() - self.window..].iter().sum::<f64>() / self.window as f64;
        Ok(vec![mean; steps])
    }
}

// ==================== Exponential smoothing ====================

/// Holt-Winters additive smoothing with a daily season; simple exponential smoothing when the
/// history is shorter than two days. Smoothing parameters minimise the one-step-ahead error.
pub struct ExponentialSmoothingModel;

impl ExponentialSmoothingModel {
    fn simple(values: &[f64], alpha: f64) -> (f64, f64) {
        let mut level = values[0];
        let mut sse = 0.0;
        for value in &values[1..] {
            sse += (value - level).powi(2);
            level = alpha * value + (1.0 - alpha) * level;
        }
        (sse, level)
    }

    fn holt_winters(values: &[f64], period: usize, alpha: f64, gamma: f64) -> (f64, f64, Vec<f64>) {
        let warmup = 2 * period;
        let mut level = values[..warmup].iter().sum::<f64>() / warmup as f64;
        let mut seasonal: Vec<f64> = (0..period).map(|i| (values[i] + values[i + period]) / 2.0 - level).collect();
        let mut sse = 0.0;
        for (t, value) in values.iter().enumerate().skip(warmup) {
            let season = seasonal[t % period];
            sse += (value - level - season).powi(2);
            level = alpha * (value - season) + (1.0 - alpha) * level;
            seasonal[t % period] = gamma * (value - level) + (1.0 - gamma) * season;
        }
        (sse, level, seasonal)
    }
}

impl ForecastModel for ExponentialSmoothingModel {
    fn info(&self) -> ModelInfo {
        model_info(
            "exp_smoothing_v1",
            "Holt-Winters additive exponential smoothing with a daily season (simple smoothing on short history)",
            ModelType::ExponentialSmoothing,
            10,
        )
    }

    fn forecast(&self, series: &TimeSeries, steps: usize) -> Result<Vec<f64>> {
        let values = &series.values;
        let n = values.len();
        if n < 2 {
            return Err(AppError::InsufficientData { required: 2, available: n });
        }
        let best = |left: &f64, right: &f64| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal);

        let period = series.steps_per_day();
        if period >= 2 && n > 2 * period {
            let (_, level, seasonal) = [0.05, 0.1, 0.2, 0.4, 0.7]
                .into_iter()
                .flat_map(|alpha| [0.05, 0.15, 0.3].into_iter().map(move |gamma| (alpha, gamma)))
                .map(|(alpha, gamma)| Self::holt_winters(values, period, alpha, gamma))
                .min_by(|left, right| best(&left.0, &right.0))
                .ok_or_else(|| AppError::MlInference("Exponential smoothing could not be fitted".into()))?;
            return Ok((n..n + steps).map(|t| level + seasonal[t % period]).collect());
        }

        let (_, level) = [0.1, 0.2, 0.3, 0.5, 0.7, 0.9]
            .into_iter()
            .map(|alpha| Self::simple(values, alpha))
            .min_by(|left, right| best(&left.0, &right.0))
            .ok_or_else(|| AppError::MlInference("Exponential smoothing could not be fitted".into()))?;
        Ok(vec![level; steps])
    }
}

// ==================== Random forest ====================

/// Random forest on recent lags, the values one day and one week earlier, and time of day.
/// Multi-step forecasts are produced recursively.
pub struct RandomForestModel {
    n_trees: usize,
    max_depth: u16,
    lags: usize,
    max_training_rows: usize,
}

impl RandomForestModel {
    pub fn new() -> Self {
        Self { n_trees: 50, max_depth: 12, lags: 6, max_training_rows: 3000 }
    }

    fn features(&self, series: &TimeSeries, values: &[f64], t: usize, seasonal_lags: &[usize]) -> Vec<f64> {
        let mut row: Vec<f64> = (1..=self.lags).map(|lag| values[t - lag]).collect();
        row.extend(seasonal_lags.iter().map(|lag| values[t - lag]));
        let angle = 2.0 * PI * series.time_at(t).timestamp().div_euclid(60) as f64 / 1440.0;
        row.push(angle.sin());
        row.push(angle.cos());
        row
    }
}

impl Default for RandomForestModel {
    fn default() -> Self {
        Self::new()
    }
}

impl ForecastModel for RandomForestModel {
    fn info(&self) -> ModelInfo {
        model_info(
            "rf_v1",
            "Random forest on recent lags, same time yesterday and last week, and time of day",
            ModelType::RandomForest,
            80,
        )
    }

    fn forecast(&self, series: &TimeSeries, steps: usize) -> Result<Vec<f64>> {
        let n = series.len();
        let required = self.lags + 10;
        if n < required {
            return Err(AppError::InsufficientData { required, available: n });
        }
        let day = series.steps_per_day();
        let seasonal_lags: Vec<usize> = [day, 7 * day]
            .into_iter()
            .filter(|lag| *lag > self.lags && n >= lag + 200)
            .collect();
        let max_lag = seasonal_lags.iter().copied().max().unwrap_or(0).max(self.lags);
        let first = max_lag.max(n.saturating_sub(self.max_training_rows));

        let rows: Vec<Vec<f64>> = (first..n).map(|t| self.features(series, &series.values, t, &seasonal_lags)).collect();
        let width = rows[0].len();
        let matrix = DenseMatrix::new(rows.len(), width, rows.into_iter().flatten().collect(), false)
            .map_err(|e| AppError::MlInference(format!("RF features: {}", e)))?;
        let targets = series.values[first..].to_vec();
        let params = RandomForestRegressorParameters::default()
            .with_n_trees(self.n_trees)
            .with_max_depth(self.max_depth)
            .with_min_samples_leaf(3)
            .with_seed(0);
        let model = RandomForestRegressor::fit(&matrix, &targets, params)
            .map_err(|e| AppError::MlInference(format!("RF training failed: {}", e)))?;

        let mut extended = series.values.clone();
        for _ in 0..steps {
            let row = self.features(series, &extended, extended.len(), &seasonal_lags);
            let x = DenseMatrix::new(1, width, row, false)
                .map_err(|e| AppError::MlInference(format!("RF features: {}", e)))?;
            let prediction = model.predict(&x)
                .map_err(|e| AppError::MlInference(format!("RF prediction failed: {}", e)))?[0];
            extended.push(prediction.max(0.0));
        }
        Ok(extended.split_off(n))
    }
}
