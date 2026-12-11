//! Experiment on the PeMS04 dataset: accuracy of every forecasting model and processing time.
//! Needs no database. Writes a Markdown report.
//!
//! Run from `traffic-core/`:
//!
//! ```text
//! cargo run --release --bin experiment
//! ```

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use traffic_core::analysis::{self, Sample};
use traffic_core::config::MlConfig;
use traffic_core::dataset::{PemsDataset, STEP_MINUTES};
use traffic_core::ml::{error_metrics, MlEngine, AUTO_MODEL};

const DATASET: &str = "../data/PEMS04.npz";
const REPORT: &str = "../docs/experiment.md";

const STEPS_PER_DAY: usize = (1440 / STEP_MINUTES) as usize;
const HORIZONS_MINUTES: [usize; 3] = [15, 60, 240];
const SENSORS: usize = 10;
const ORIGINS: usize = 14;
/// 13 hours between forecast start points, so that they fall on different times of day.
const ORIGIN_SPACING: usize = 13 * 12;
const HISTORY_DAYS: usize = 21;

/// Actual and predicted values per (model, horizon).
type Pairs = BTreeMap<(String, usize), (Vec<f64>, Vec<f64>)>;

fn main() -> anyhow::Result<()> {
    let started = Instant::now();
    let dataset = PemsDataset::load(DATASET)?;
    let load_seconds = started.elapsed().as_secs_f64();
    let engine = MlEngine::new(MlConfig::default());
    let models: Vec<String> = engine.get_available_models().into_iter().map(|model| model.name).collect();

    println!("{} intervals x {} sensors", dataset.steps(), dataset.sensors());
    let (pairs, chosen) = accuracy(&dataset, &engine, &models)?;

    println!("Measuring model fitting time");
    let timings = model_timings(&dataset, &engine, &models)?;

    println!("Measuring analysis throughput");
    let throughput = analysis_throughput(&dataset);

    let report = render(&dataset, load_seconds, &models, &pairs, &chosen, &timings, &throughput)?;
    std::fs::create_dir_all("../docs")?;
    std::fs::write(REPORT, report)?;
    println!("Report written to {REPORT} in {:.0} s", started.elapsed().as_secs_f64());
    Ok(())
}

/// Every model forecasts from the same start points; automatic selection is scored alongside.
fn accuracy(
    dataset: &PemsDataset,
    engine: &MlEngine,
    models: &[String],
) -> anyhow::Result<(Pairs, BTreeMap<String, usize>)> {
    let max_steps = HORIZONS_MINUTES[HORIZONS_MINUTES.len() - 1] / STEP_MINUTES as usize;
    let jobs: Vec<(usize, usize)> = (0..SENSORS)
        .map(|i| i * dataset.sensors() / SENSORS)
        .flat_map(|sensor| (0..ORIGINS).map(move |i| (sensor, dataset.steps() - max_steps - i * ORIGIN_SPACING)))
        .collect();

    let pairs = Mutex::new(Pairs::new());
    let chosen = Mutex::new(BTreeMap::<String, usize>::new());
    let next = AtomicUsize::new(0);
    let workers = (std::thread::available_parallelism().map_or(4, |n| n.get()) / 2).max(1);

    std::thread::scope(|scope| -> anyhow::Result<()> {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                scope.spawn(|| -> anyhow::Result<()> {
                    while let Some(&(sensor, origin)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                        let history = dataset.series(sensor, origin - HISTORY_DAYS * STEPS_PER_DAY, origin);
                        let actual = dataset.series(sensor, origin, origin + max_steps).values;
                        let record = |name: &str, minutes: usize, predicted: &[f64]| {
                            let mut pairs = pairs.lock().unwrap();
                            let entry = pairs.entry((name.to_string(), minutes)).or_default();
                            entry.0.extend_from_slice(&actual[..predicted.len()]);
                            entry.1.extend_from_slice(predicted);
                        };

                        for name in models {
                            let forecast = engine.predict_with(name, &history, max_steps)?;
                            for minutes in HORIZONS_MINUTES {
                                record(name, minutes, &forecast[..minutes / STEP_MINUTES as usize]);
                            }
                        }
                        for minutes in HORIZONS_MINUTES {
                            let output = engine.forecast(Some(AUTO_MODEL), &history, minutes as i32)?;
                            let predicted: Vec<f64> = output.predictions.iter().map(|p| p.vehicle_count).collect();
                            record(AUTO_MODEL, minutes, &predicted);
                            *chosen.lock().unwrap().entry(output.model_name).or_default() += 1;
                        }

                        let finished = next.load(Ordering::Relaxed).min(jobs.len());
                        if finished % 20 == 0 {
                            println!("  {finished}/{} forecast start points", jobs.len());
                        }
                    }
                    Ok(())
                })
            })
            .collect();
        for handle in handles {
            handle.join().map_err(|_| anyhow::anyhow!("a worker thread panicked"))??;
        }
        Ok(())
    })?;

    Ok((pairs.into_inner()?, chosen.into_inner()?))
}

/// Seconds to fit one model and forecast an hour, for several history lengths.
fn model_timings(dataset: &PemsDataset, engine: &MlEngine, models: &[String]) -> anyhow::Result<Vec<(String, Vec<f64>)>> {
    models
        .iter()
        .map(|name| {
            let seconds = [7, 14, HISTORY_DAYS]
                .into_iter()
                .map(|days| {
                    let history = dataset.series(0, dataset.steps() - days * STEPS_PER_DAY, dataset.steps());
                    let started = Instant::now();
                    for _ in 0..3 {
                        engine.predict_with(name, &history, 12)?;
                    }
                    Ok(started.elapsed().as_secs_f64() / 3.0)
                })
                .collect::<anyhow::Result<Vec<f64>>>()?;
            Ok((name.clone(), seconds))
        })
        .collect()
}

/// Time to analyse all sensors over a growing number of days: (days, records, seconds).
fn analysis_throughput(dataset: &PemsDataset) -> Vec<(usize, usize, f64)> {
    let all_days = dataset.steps() / STEPS_PER_DAY;
    [1, 7, 30, all_days]
        .into_iter()
        .map(|days| {
            let steps = days * STEPS_PER_DAY;
            let started = Instant::now();
            for sensor in 0..dataset.sensors() {
                let samples: Vec<Sample> = (0..steps)
                    .map(|step| {
                        let reading = dataset.reading(step, sensor);
                        Sample {
                            time: reading.time,
                            vehicle_count: reading.vehicle_count as f64,
                            speed_kmh: Some(reading.speed_kmh),
                            occupancy_percent: Some(reading.occupancy_percent),
                        }
                    })
                    .collect();
                std::hint::black_box(analysis::analyze(&samples));
            }
            (days, steps * dataset.sensors(), started.elapsed().as_secs_f64())
        })
        .collect()
}

fn label(name: &str) -> &str {
    match name {
        "auto" => "Автоматичний вибір",
        "arima_v1" => "ARIMA(2,1,2)",
        "sarima_v1" => "Сезонна ARIMA",
        "exp_smoothing_v1" => "Метод Холта–Вінтерса",
        "linear_v1" => "Лінійна регресія з гармоніками",
        "moving_avg_v1" => "Ковзне середнє",
        "rf_v1" => "Випадковий ліс",
        "seasonal_naive_v1" => "Сезонний наївний (базовий)",
        other => other,
    }
}

fn render(
    dataset: &PemsDataset,
    load_seconds: f64,
    models: &[String],
    pairs: &Pairs,
    chosen: &BTreeMap<String, usize>,
    timings: &[(String, Vec<f64>)],
    throughput: &[(usize, usize, f64)],
) -> anyhow::Result<String> {
    let mut out = String::new();
    let records = dataset.steps() * dataset.sensors();
    let cpus = std::thread::available_parallelism().map_or(0, |n| n.get());

    writeln!(out, "# Експеримент на наборі даних PeMS04\n")?;
    writeln!(out, "Звіт згенеровано командою `cargo run --release --bin experiment`.\n")?;
    writeln!(out, "## Дані\n")?;
    writeln!(
        out,
        "- {} датчиків, {} інтервалів по {STEP_MINUTES} хвилин ({} днів, з {} по {});",
        dataset.sensors(),
        dataset.steps(),
        dataset.steps() / STEPS_PER_DAY,
        dataset.time_at(0).format("%d.%m.%Y"),
        dataset.time_at(dataset.steps() - 1).format("%d.%m.%Y"),
    )?;
    writeln!(out, "- {records} записів, у кожному кількість транспортних засобів, зайнятість смуги та швидкість;")?;
    writeln!(out, "- архів зчитується за {load_seconds:.2} с.\n")?;

    writeln!(out, "## Методика\n")?;
    writeln!(
        out,
        "Взято {SENSORS} датчиків, рівномірно вибраних із набору. Для кожного є {ORIGINS} моментів \
         прогнозу з кроком {} годин наприкінці періоду. Модель бачить лише {HISTORY_DAYS} день \
         історії до цього моменту, її прогноз порівнюється з тим, що було виміряно насправді.\n",
        ORIGIN_SPACING / 12
    )?;
    writeln!(
        out,
        "Метрики: MAE (середня абсолютна похибка, авто за 5 хвилин), RMSE (середньоквадратична) та \
         sMAPE (симетрична відносна, %). Менше означає краще.\n"
    )?;

    writeln!(out, "## Точність прогнозування")?;
    let names: Vec<&str> = models.iter().map(String::as_str).chain([AUTO_MODEL]).collect();
    for minutes in HORIZONS_MINUTES {
        let mut rows: Vec<(&str, f64, f64, f64)> = names
            .iter()
            .filter_map(|name| {
                let (actual, predicted) = pairs.get(&(name.to_string(), minutes))?;
                let (mae, rmse, _, smape) = error_metrics(actual, predicted);
                Some((*name, mae, rmse, smape))
            })
            .collect();
        rows.sort_by(|a, b| a.1.total_cmp(&b.1));

        writeln!(out, "\n### Горизонт {minutes} хвилин\n")?;
        writeln!(out, "| Модель | MAE | RMSE | sMAPE, % |")?;
        writeln!(out, "|---|---:|---:|---:|")?;
        for (name, mae, rmse, smape) in rows {
            writeln!(out, "| {} | {mae:.2} | {rmse:.2} | {smape:.2} |", label(name))?;
        }
    }

    writeln!(out, "\n## Які моделі обирав автоматичний вибір\n")?;
    let total: usize = chosen.values().sum();
    let mut picks: Vec<_> = chosen.iter().collect();
    picks.sort_by(|a, b| b.1.cmp(a.1));
    writeln!(out, "| Модель | Частка запусків, % |")?;
    writeln!(out, "|---|---:|")?;
    for (name, count) in picks {
        writeln!(out, "| {} | {:.1} |", label(name), *count as f64 / total as f64 * 100.0)?;
    }

    writeln!(out, "\n## Час навчання та прогнозу однієї моделі, с\n")?;
    writeln!(out, "| Модель | 7 днів історії | 14 днів | {HISTORY_DAYS} день |")?;
    writeln!(out, "|---|---:|---:|---:|")?;
    for (name, seconds) in timings {
        writeln!(out, "| {} | {:.4} | {:.4} | {:.4} |", label(name), seconds[0], seconds[1], seconds[2])?;
    }

    writeln!(out, "\n## Швидкість аналізу всього масиву\n")?;
    writeln!(
        out,
        "Для кожного з {} датчиків будуються добовий і тижневий профілі, визначаються години пік \
         та затори. Обчислення в один потік, логічних ядер у системі: {cpus}.\n",
        dataset.sensors()
    )?;
    writeln!(out, "| Період, днів | Записів | Час, с | Записів за секунду |")?;
    writeln!(out, "|---:|---:|---:|---:|")?;
    for (days, records, seconds) in throughput {
        writeln!(out, "| {days} | {records} | {seconds:.3} | {:.0} |", *records as f64 / seconds)?;
    }
    Ok(out)
}
