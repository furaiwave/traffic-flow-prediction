//! Imports the PeMS04 dataset into the database.
//!
//! Run from `traffic-core/`:
//!
//! ```text
//! cargo run --release --bin import_pems                          # everything
//! cargo run --release --bin import_pems -- --sensors 20 --days 30
//! ```
//!
//! Running it again overwrites the same rows, it does not duplicate them.

use std::ops::Range;
use std::sync::Arc;
use std::time::Instant;

use anyhow::{bail, Context};
use tokio::task::JoinSet;

use traffic_core::config::Config;
use traffic_core::dataset::{PemsDataset, STEP_MINUTES};
use traffic_core::db::Database;
use traffic_core::error::AppError;
use traffic_core::models::{CreateStationRequest, IngestObservationRequest, IngestObservationWithTime};
use traffic_core::services::{StationService, TrafficService};

const PARALLEL_SENSORS: usize = 4;
const MAX_ATTEMPTS: u32 = 5;
/// Rows are written one time block at a time (6 days). The primary key starts with the time, so
/// this appends to the end of the index; sensor after sensor over the whole period is far slower.
const BLOCK_STEPS: usize = 6 * (1440 / STEP_MINUTES) as usize;
const SOURCE: &str = "pems04";

struct Options {
    file: String,
    sensors: Option<usize>,
    days: Option<usize>,
}

fn parse_options() -> anyhow::Result<Options> {
    let mut options = Options { file: "../data/PEMS04.npz".into(), sensors: None, days: None };
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let value = args.next().with_context(|| format!("missing value for {flag}"))?;
        match flag.as_str() {
            "--file" => options.file = value,
            "--sensors" => options.sensors = Some(value.parse().context("--sensors must be a number")?),
            "--days" => options.days = Some(value.parse().context("--days must be a number")?),
            _ => bail!("unknown option {flag}; expected --file, --sensors or --days"),
        }
    }
    Ok(options)
}

fn observations(dataset: &PemsDataset, sensor: usize, steps: Range<usize>) -> Vec<IngestObservationWithTime> {
    steps
        .map(|step| {
            let reading = dataset.reading(step, sensor);
            IngestObservationWithTime {
                time: reading.time,
                data: IngestObservationRequest {
                    vehicle_count: reading.vehicle_count,
                    avg_speed_kmh: Some(reading.speed_kmh),
                    occupancy_percent: Some(reading.occupancy_percent),
                    vehicle_types: None,
                    weather_data: None,
                    quality_score: None,
                    source: Some(SOURCE.into()),
                },
            }
        })
        .collect()
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    let options = parse_options()?;
    let config = Config::load()?;

    let dataset = PemsDataset::load(&options.file)?;
    let sensors = options.sensors.unwrap_or(usize::MAX).min(dataset.sensors());
    let steps_per_day = (1440 / STEP_MINUTES) as usize;
    // With --days the most recent part of the dataset is taken.
    let steps = options.days.map_or(dataset.steps(), |days| (days * steps_per_day).min(dataset.steps()));
    let first_step = dataset.steps() - steps;
    println!("Importing {sensors} sensors x {steps} intervals = {} rows", sensors * steps);

    let db = Database::with_config(&config.database).await?;
    db.migrate().await?;
    let stations = StationService::new(db.pool().clone());
    let traffic = Arc::new(TrafficService::new(db.pool().clone()));

    let mut station_ids = Vec::with_capacity(sensors);
    for sensor in 0..sensors {
        let external_id = format!("PEMS04_{sensor:03}");
        let station = match stations.get_by_external_id(&external_id).await? {
            Some(station) => station,
            None => {
                stations
                    .create(CreateStationRequest {
                        external_id,
                        name: format!("PeMS04 - sensor {sensor:03}"),
                        // The dataset has no coordinates: this is the centre of the area it covers.
                        location_lat: 37.7749,
                        location_lng: -122.4194,
                        road_type: Some("highway".into()),
                        lane_count: None,
                        speed_limit: None,
                        sensor_type: Some("inductive_loop".into()),
                        metadata: Some(serde_json::json!({
                            "dataset": "PeMS04",
                            "sensor_index": sensor,
                            "coordinates": "approximate, not part of the dataset",
                        })),
                    })
                    .await?
            }
        };
        station_ids.push(station.id);
    }

    let started = Instant::now();
    let mut rows = 0;

    for block_start in (first_step..dataset.steps()).step_by(BLOCK_STEPS) {
        let block = block_start..(block_start + BLOCK_STEPS).min(dataset.steps());
        let mut tasks = JoinSet::new();
        for (sensor, &station_id) in station_ids.iter().enumerate() {
            if tasks.len() >= PARALLEL_SENSORS {
                rows += tasks.join_next().await.context("no running import")???;
            }
            let observations = observations(&dataset, sensor, block.clone());
            let traffic = traffic.clone();
            tasks.spawn(async move {
                // Parallel inserts can deadlock in MySQL; the rejected batch just has to be resent.
                let mut attempt = 1;
                loop {
                    match traffic.ingest_batch(station_id, observations.clone()).await {
                        Ok(response) => return Ok::<_, AppError>(response.inserted),
                        Err(AppError::Database(_)) if attempt < MAX_ATTEMPTS => attempt += 1,
                        Err(error) => return Err(error),
                    }
                }
            });
        }
        while let Some(result) = tasks.join_next().await {
            rows += result??;
        }
        println!(
            "  up to {}: {rows} rows, {:.0} rows/s",
            dataset.time_at(block.end - 1).format("%Y-%m-%d"),
            rows as f64 / started.elapsed().as_secs_f64()
        );
    }

    let seconds = started.elapsed().as_secs_f64();
    println!("Imported {rows} rows in {seconds:.1} s ({:.0} rows/s)", rows as f64 / seconds);
    println!("To see the stations in the web interface press the sync button on the stations page.");
    Ok(())
}
