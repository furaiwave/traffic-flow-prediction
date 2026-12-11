//! Loader for the PeMS04 dataset (`.npz` archive)
//!
//! The archive holds one array `data` of shape `(time steps, sensors, 3)`. The three features are
//! the vehicle count over a 5-minute interval, lane occupancy as a fraction, and average speed in
//! miles per hour.

use std::fs::File;
use std::path::Path;

use anyhow::{bail, Context};
use chrono::{DateTime, Duration, TimeZone, Utc};
use ndarray::Array3;
use ndarray_npy::NpzReader;

use crate::timeseries::TimeSeries;

pub const STEP_MINUTES: i64 = 5;
const KMH_PER_MPH: f64 = 1.609344;

/// One measurement converted to the units used by the application.
#[derive(Debug, Clone, Copy)]
pub struct Reading {
    pub time: DateTime<Utc>,
    pub vehicle_count: i32,
    pub occupancy_percent: f64,
    pub speed_kmh: f64,
}

pub struct PemsDataset {
    data: Array3<f64>,
    start: DateTime<Utc>,
}

impl PemsDataset {
    /// PeMS04 covers January and February 2018.
    pub fn default_start() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2018, 1, 1, 0, 0, 0).unwrap()
    }

    pub fn load(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let path = path.as_ref();
        let file = File::open(path).with_context(|| format!("cannot open {}", path.display()))?;
        let mut archive = NpzReader::new(file).context("not a valid .npz archive")?;
        let name = archive
            .names()?
            .into_iter()
            .find(|name| name.trim_end_matches(".npy") == "data")
            .context("the archive has no array named 'data'")?;
        let data: Array3<f64> = archive.by_name(&name).context("'data' must be a 3-dimensional float64 array")?;
        if data.shape()[2] < 3 {
            bail!("'data' must have at least 3 features, found {}", data.shape()[2]);
        }
        Ok(Self { data, start: Self::default_start() })
    }

    pub fn steps(&self) -> usize {
        self.data.shape()[0]
    }

    pub fn sensors(&self) -> usize {
        self.data.shape()[1]
    }

    pub fn time_at(&self, step: usize) -> DateTime<Utc> {
        self.start + Duration::minutes(STEP_MINUTES * step as i64)
    }

    pub fn reading(&self, step: usize, sensor: usize) -> Reading {
        let feature = |index: usize| {
            let value = self.data[[step, sensor, index]];
            if value.is_finite() { value.max(0.0) } else { 0.0 }
        };
        Reading {
            time: self.time_at(step),
            vehicle_count: feature(0).round() as i32,
            occupancy_percent: (feature(1) * 100.0).min(100.0),
            speed_kmh: (feature(2) * KMH_PER_MPH).min(200.0),
        }
    }

    /// Vehicle counts of one sensor over the steps `from..to`.
    pub fn series(&self, sensor: usize, from: usize, to: usize) -> TimeSeries {
        let values: Vec<f64> = (from..to).map(|step| self.reading(step, sensor).vehicle_count as f64).collect();
        TimeSeries {
            start: self.time_at(from),
            step_minutes: STEP_MINUTES,
            observed: values.len(),
            values,
        }
    }
}
