//! Descriptive analysis of a station's traffic: daily and weekly profiles, peak hours, congestion

use std::collections::BTreeMap;

use chrono::{DateTime, Datelike, NaiveDate, Timelike, Utc};
use serde::Serialize;

/// Speed below this share of the free-flow speed counts as congestion.
const CONGESTION_SPEED_RATIO: f64 = 0.6;
/// Shorter slowdowns are treated as noise.
const MIN_EPISODE_MINUTES: i64 = 15;
const MAX_EPISODES: usize = 5;
/// A day takes part in the weekly profile only if this share of it was observed.
const MIN_DAY_COVERAGE: f64 = 0.9;

#[derive(Debug, Clone, Copy)]
pub struct Sample {
    pub time: DateTime<Utc>,
    pub vehicle_count: f64,
    pub speed_kmh: Option<f64>,
    pub occupancy_percent: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct HourProfile {
    pub hour: u32,
    /// Average vehicles per hour on Monday to Friday.
    pub weekday_vehicles: Option<f64>,
    /// Average vehicles per hour on Saturday and Sunday.
    pub weekend_vehicles: Option<f64>,
    pub avg_speed_kmh: Option<f64>,
    pub avg_occupancy: Option<f64>,
    pub congestion_percent: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DayProfile {
    /// 1 is Monday, 7 is Sunday.
    pub weekday: u32,
    pub days: usize,
    pub avg_daily_vehicles: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Peak {
    pub hour: u32,
    pub vehicles_per_hour: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct CongestionEpisode {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
    pub duration_minutes: i64,
    pub min_speed_kmh: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct TrafficAnalysis {
    pub from: DateTime<Utc>,
    pub to: DateTime<Utc>,
    pub samples: usize,
    pub step_minutes: i64,
    pub total_vehicles: f64,
    pub avg_vehicles_per_hour: f64,
    /// 85th percentile of the observed speed.
    pub free_flow_speed_kmh: Option<f64>,
    pub congestion_threshold_kmh: Option<f64>,
    pub congestion_percent: Option<f64>,
    /// Busiest hour of a working day before noon.
    pub morning_peak: Option<Peak>,
    /// Busiest hour of a working day from noon on.
    pub evening_peak: Option<Peak>,
    pub hourly_profile: Vec<HourProfile>,
    pub weekday_profile: Vec<DayProfile>,
    /// The longest congestion episodes, longest first.
    pub congestion_episodes: Vec<CongestionEpisode>,
}

#[derive(Default, Clone, Copy)]
struct Mean {
    sum: f64,
    count: usize,
}

impl Mean {
    fn add(&mut self, value: f64) {
        self.sum += value;
        self.count += 1;
    }

    fn get(&self) -> Option<f64> {
        (self.count > 0).then(|| self.sum / self.count as f64)
    }
}

/// Analyses samples sorted by time. All hours and weekdays are in UTC.
pub fn analyze(samples: &[Sample]) -> Option<TrafficAnalysis> {
    let (first, last) = (samples.first()?, samples.last()?);
    let step_minutes = median_step_minutes(samples);
    let per_hour = 60.0 / step_minutes as f64;

    let mut speeds: Vec<f64> = samples.iter().filter_map(|s| s.speed_kmh).filter(|v| *v > 0.0).collect();
    speeds.sort_unstable_by(f64::total_cmp);
    let free_flow = speeds.get(speeds.len().saturating_sub(1) * 85 / 100).copied();
    let threshold = free_flow.map(|speed| speed * CONGESTION_SPEED_RATIO);

    let mut weekday = [Mean::default(); 24];
    let mut weekend = [Mean::default(); 24];
    let mut speed = [Mean::default(); 24];
    let mut occupancy = [Mean::default(); 24];
    let mut congested = [Mean::default(); 24];
    let mut congested_total = Mean::default();
    let mut days: BTreeMap<NaiveDate, Mean> = BTreeMap::new();

    for sample in samples {
        let hour = sample.time.hour() as usize;
        let volume = sample.vehicle_count * per_hour;
        if sample.time.weekday().number_from_monday() <= 5 {
            weekday[hour].add(volume);
        } else {
            weekend[hour].add(volume);
        }
        days.entry(sample.time.date_naive()).or_default().add(sample.vehicle_count);
        if let Some(value) = sample.speed_kmh.filter(|v| *v > 0.0) {
            speed[hour].add(value);
            if let Some(threshold) = threshold {
                let flag = if value < threshold { 100.0 } else { 0.0 };
                congested[hour].add(flag);
                congested_total.add(flag);
            }
        }
        if let Some(value) = sample.occupancy_percent {
            occupancy[hour].add(value);
        }
    }

    let hourly_profile: Vec<HourProfile> = (0..24)
        .map(|hour| HourProfile {
            hour: hour as u32,
            weekday_vehicles: weekday[hour].get(),
            weekend_vehicles: weekend[hour].get(),
            avg_speed_kmh: speed[hour].get(),
            avg_occupancy: occupancy[hour].get(),
            congestion_percent: congested[hour].get(),
        })
        .collect();

    let peak = |hours: std::ops::Range<usize>| {
        hours
            .filter_map(|hour| {
                weekday[hour].get().or_else(|| weekend[hour].get()).map(|volume| Peak {
                    hour: hour as u32,
                    vehicles_per_hour: volume,
                })
            })
            .max_by(|a, b| a.vehicles_per_hour.total_cmp(&b.vehicles_per_hour))
    };

    let samples_per_day = 1440.0 / step_minutes as f64;
    let mut week = [Mean::default(); 7];
    for (date, day) in &days {
        if day.count as f64 >= MIN_DAY_COVERAGE * samples_per_day {
            if let Some(mean) = day.get() {
                week[date.weekday().num_days_from_monday() as usize].add(mean * samples_per_day);
            }
        }
    }
    let weekday_profile = week
        .iter()
        .enumerate()
        .map(|(i, mean)| DayProfile { weekday: i as u32 + 1, days: mean.count, avg_daily_vehicles: mean.get() })
        .collect();

    let total_vehicles: f64 = samples.iter().map(|s| s.vehicle_count).sum();

    Some(TrafficAnalysis {
        from: first.time,
        to: last.time,
        samples: samples.len(),
        step_minutes,
        total_vehicles,
        avg_vehicles_per_hour: total_vehicles / samples.len() as f64 * per_hour,
        free_flow_speed_kmh: free_flow,
        congestion_threshold_kmh: threshold,
        congestion_percent: congested_total.get(),
        morning_peak: peak(0..12),
        evening_peak: peak(12..24),
        hourly_profile,
        weekday_profile,
        congestion_episodes: threshold
            .map(|threshold| congestion_episodes(samples, threshold, step_minutes))
            .unwrap_or_default(),
    })
}

fn median_step_minutes(samples: &[Sample]) -> i64 {
    let mut gaps: Vec<i64> = samples
        .windows(2)
        .map(|pair| (pair[1].time - pair[0].time).num_minutes())
        .filter(|gap| *gap > 0)
        .collect();
    gaps.sort_unstable();
    gaps.get(gaps.len() / 2).copied().unwrap_or(5)
}

fn congestion_episodes(samples: &[Sample], threshold: f64, step_minutes: i64) -> Vec<CongestionEpisode> {
    let mut episodes = Vec::new();
    let mut current: Option<CongestionEpisode> = None;
    for sample in samples {
        let slow = sample.speed_kmh.filter(|v| *v > 0.0 && *v < threshold);
        let continues = current
            .as_ref()
            .is_some_and(|episode| (sample.time - episode.end).num_minutes() <= 2 * step_minutes);
        match slow {
            Some(speed) if continues => {
                if let Some(episode) = current.as_mut() {
                    episode.end = sample.time;
                    episode.min_speed_kmh = episode.min_speed_kmh.min(speed);
                }
            }
            _ => {
                episodes.extend(current.take());
                current = slow.map(|speed| CongestionEpisode {
                    start: sample.time,
                    end: sample.time,
                    duration_minutes: 0,
                    min_speed_kmh: speed,
                });
            }
        }
    }
    episodes.extend(current);

    for episode in &mut episodes {
        episode.duration_minutes = (episode.end - episode.start).num_minutes() + step_minutes;
    }
    episodes.retain(|episode| episode.duration_minutes >= MIN_EPISODE_MINUTES);
    episodes.sort_by(|a, b| b.duration_minutes.cmp(&a.duration_minutes).then(a.start.cmp(&b.start)));
    episodes.truncate(MAX_EPISODES);
    episodes
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, TimeZone};

    /// Two weeks of 5-minute data starting on a Monday, with a rush hour at 08:00 and 17:00.
    fn two_weeks() -> Vec<Sample> {
        let start = Utc.with_ymd_and_hms(2024, 3, 4, 0, 0, 0).unwrap();
        (0..14 * 288)
            .map(|i| {
                let time = start + Duration::minutes(5 * i);
                let (count, speed) = match time.hour() {
                    8 => (100.0, 30.0),
                    17 => (120.0, 100.0),
                    _ => (10.0, 100.0),
                };
                Sample { time, vehicle_count: count, speed_kmh: Some(speed), occupancy_percent: Some(5.0) }
            })
            .collect()
    }

    #[test]
    fn finds_peak_hours() {
        let analysis = analyze(&two_weeks()).unwrap();

        assert_eq!(analysis.step_minutes, 5);
        assert_eq!(analysis.morning_peak.as_ref().unwrap().hour, 8);
        assert_eq!(analysis.evening_peak.as_ref().unwrap().hour, 17);
        assert!((analysis.evening_peak.unwrap().vehicles_per_hour - 1440.0).abs() < 1e-9);
        assert!(analysis.weekday_profile.iter().all(|day| day.days == 2));
    }

    #[test]
    fn detects_congestion_episodes() {
        let analysis = analyze(&two_weeks()).unwrap();

        assert_eq!(analysis.free_flow_speed_kmh, Some(100.0));
        assert!((analysis.congestion_percent.unwrap() - 100.0 / 24.0).abs() < 1e-9);
        assert_eq!(analysis.congestion_episodes.len(), MAX_EPISODES);
        assert!(analysis.congestion_episodes.iter().all(|episode| episode.duration_minutes == 60));
    }

    #[test]
    fn empty_input_has_no_analysis() {
        assert!(analyze(&[]).is_none());
    }
}
