//! Regular time series built from raw, possibly irregular, sensor observations

use chrono::{DateTime, Duration, Utc};

/// Vehicle counts on a regular time grid.
#[derive(Debug, Clone)]
pub struct TimeSeries {
    /// Time of the first grid point.
    pub start: DateTime<Utc>,
    pub step_minutes: i64,
    pub values: Vec<f64>,
    /// Number of grid points backed by at least one real observation; the rest are interpolated.
    pub observed: usize,
}

impl TimeSeries {
    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    pub fn time_at(&self, index: usize) -> DateTime<Utc> {
        self.start + Duration::minutes(self.step_minutes * index as i64)
    }

    /// Number of grid points in one day (at least 1).
    pub fn steps_per_day(&self) -> usize {
        ((1440.0 / self.step_minutes as f64).round() as usize).max(1)
    }

    /// The first `len` points of the series.
    pub fn head(&self, len: usize) -> TimeSeries {
        TimeSeries {
            start: self.start,
            step_minutes: self.step_minutes,
            values: self.values[..len.min(self.values.len())].to_vec(),
            observed: self.observed,
        }
    }

    /// Builds a regular series from observations sorted by time.
    ///
    /// The sampling interval is taken as the median gap between observations. Observations that
    /// fall into the same grid cell are averaged, empty cells are filled by linear interpolation.
    /// When the grid would exceed `max_points`, the step is widened by an integer factor.
    pub fn from_observations(points: &[(DateTime<Utc>, f64)], max_points: usize) -> Option<TimeSeries> {
        let (first, last) = (points.first()?.0, points.last()?.0);
        if points.len() < 2 || last <= first || max_points < 2 {
            return None;
        }

        let mut gaps: Vec<i64> = points
            .windows(2)
            .map(|pair| (pair[1].0 - pair[0].0).num_seconds())
            .filter(|gap| *gap > 0)
            .collect();
        if gaps.is_empty() {
            return None;
        }
        gaps.sort_unstable();
        let native_step = ((gaps[gaps.len() / 2] as f64 / 60.0).round() as i64).max(1);

        let span_minutes = (last - first).num_minutes();
        let native_len = span_minutes / native_step + 1;
        let factor = (native_len as f64 / max_points as f64).ceil().max(1.0) as i64;
        let step_minutes = native_step * factor;
        let len = (span_minutes / step_minutes + 1) as usize;

        let mut sums = vec![0.0; len];
        let mut counts = vec![0u32; len];
        for (time, value) in points {
            if !value.is_finite() {
                continue;
            }
            let index = (((*time - first).num_seconds() / 60) / step_minutes) as usize;
            let index = index.min(len - 1);
            sums[index] += value;
            counts[index] += 1;
        }

        let observed = counts.iter().filter(|count| **count > 0).count();
        if observed < 2 {
            return None;
        }

        let mut values: Vec<Option<f64>> = sums
            .iter()
            .zip(&counts)
            .map(|(sum, count)| (*count > 0).then(|| sum / *count as f64))
            .collect();
        interpolate_gaps(&mut values);

        Some(TimeSeries {
            start: first,
            step_minutes,
            values: values.into_iter().map(|value| value.unwrap_or(0.0)).collect(),
            observed,
        })
    }
}

fn interpolate_gaps(values: &mut [Option<f64>]) {
    let known: Vec<usize> = (0..values.len()).filter(|i| values[*i].is_some()).collect();
    let (Some(&first), Some(&last)) = (known.first(), known.last()) else {
        return;
    };
    for i in 0..first {
        values[i] = values[first];
    }
    for i in last + 1..values.len() {
        values[i] = values[last];
    }
    for pair in known.windows(2) {
        let (left, right) = (pair[0], pair[1]);
        let (a, b) = (values[left].unwrap_or(0.0), values[right].unwrap_or(0.0));
        for i in left + 1..right {
            let weight = (i - left) as f64 / (right - left) as f64;
            values[i] = Some(a + (b - a) * weight);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn at(minute: i64) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2024, 3, 4, 0, 0, 0).unwrap() + Duration::minutes(minute)
    }

    #[test]
    fn detects_interval_and_keeps_timestamps() {
        let points: Vec<_> = (0..50).map(|i| (at(i * 5), i as f64)).collect();
        let series = TimeSeries::from_observations(&points, 10_000).unwrap();

        assert_eq!(series.step_minutes, 5);
        assert_eq!(series.len(), 50);
        assert_eq!(series.observed, 50);
        assert_eq!(series.steps_per_day(), 288);
        assert_eq!(series.time_at(49), at(245));
    }

    #[test]
    fn fills_missing_points_by_interpolation() {
        let points = vec![(at(0), 10.0), (at(5), 20.0), (at(10), 30.0), (at(25), 60.0), (at(30), 70.0)];
        let series = TimeSeries::from_observations(&points, 10_000).unwrap();

        assert_eq!(series.values, vec![10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0]);
        assert_eq!(series.observed, 5);
    }

    #[test]
    fn widens_step_when_series_is_too_long() {
        let points: Vec<_> = (0..1000).map(|i| (at(i), 100.0)).collect();
        let series = TimeSeries::from_observations(&points, 250).unwrap();

        assert_eq!(series.step_minutes, 4);
        assert_eq!(series.len(), 250);
        assert!(series.values.iter().all(|value| (*value - 100.0).abs() < 1e-9));
    }

    #[test]
    fn rejects_degenerate_input() {
        assert!(TimeSeries::from_observations(&[], 100).is_none());
        assert!(TimeSeries::from_observations(&[(at(0), 1.0)], 100).is_none());
        assert!(TimeSeries::from_observations(&[(at(0), 1.0), (at(0), 2.0)], 100).is_none());
    }
}
