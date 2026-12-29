use serde::{Deserialize, Serialize};

use crate::benchmark::BenchmarkResult;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Regression {
    pub language: String,
    pub file_name: String,
    pub metric: String,
    pub previous: f64,
    pub current: f64,
    pub change_percent: f64,
    pub regressed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegressionReport {
    pub comparisons: Vec<Regression>,
    pub regressions: usize,
    pub improvements: usize,
}

pub const REGRESSION_THRESHOLD_PERCENT: f64 = 10.0;

fn sample_median_ms(result: &BenchmarkResult) -> f64 {
    result.stats.median_ms
}

fn memory_peak(result: &BenchmarkResult) -> f64 {
    result.stats.peak_memory_mb
}

pub fn compare_runs(previous: &BenchmarkResult, current: &BenchmarkResult) -> RegressionReport {
    let mut comparisons = Vec::new();

    let prev_ms = sample_median_ms(previous);
    let curr_ms = sample_median_ms(current);
    if prev_ms > 0.0 {
        let change = (curr_ms - prev_ms) / prev_ms * 100.0;
        comparisons.push(Regression {
            language: current.language.clone(),
            file_name: current.file_name.clone(),
            metric: "mediana czasu (ms)".to_string(),
            previous: prev_ms,
            current: curr_ms,
            change_percent: change,
            regressed: change > REGRESSION_THRESHOLD_PERCENT,
        });
    }

    let prev_mem = memory_peak(previous);
    let curr_mem = memory_peak(current);
    if prev_mem > 0.0 {
        let change = (curr_mem - prev_mem) / prev_mem * 100.0;
        comparisons.push(Regression {
            language: current.language.clone(),
            file_name: current.file_name.clone(),
            metric: "szczyt pamięci (MB)".to_string(),
            previous: prev_mem,
            current: curr_mem,
            change_percent: change,
            regressed: change > REGRESSION_THRESHOLD_PERCENT,
        });
    }

    let regressions = comparisons.iter().filter(|c| c.regressed).count();
    let improvements = comparisons
        .iter()
        .filter(|c| c.change_percent < -REGRESSION_THRESHOLD_PERCENT)
        .count();

    RegressionReport {
        comparisons,
        regressions,
        improvements,
    }
}

pub fn format_summary(report: &RegressionReport) -> String {
    if report.comparisons.is_empty() {
        return "brak porównywalnych pomiarów".to_string();
    }
    format!(
        "regresje: {}, poprawy: {}, porównań: {}",
        report.regressions,
        report.improvements,
        report.comparisons.len()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::benchmark::BenchmarkStats;

    fn result(median: f64, peak_mb: f64) -> BenchmarkResult {
        BenchmarkResult {
            language: "python".to_string(),
            file_name: "main.py".to_string(),
            stats: BenchmarkStats {
                runs: 1,
                failures: 0,
                compile_time_ms: 0.0,
                avg_ms: median,
                min_ms: median,
                max_ms: median,
                median_ms: median,
                std_dev_ms: 0.0,
                peak_memory_mb: peak_mb,
                avg_cpu_percent: 1.0,
                exit_code: Some(0),
                anomalies: Vec::new(),
            },
            samples_ms: vec![median],
            error: None,
        }
    }

    #[test]
    fn detects_time_regression() {
        let report = compare_runs(&result(100.0, 10.0), &result(130.0, 10.0));
        assert_eq!(report.regressions, 1);
        assert!(report.comparisons.iter().any(|c| c.regressed));
    }

    #[test]
    fn detects_improvement() {
        let report = compare_runs(&result(100.0, 10.0), &result(70.0, 10.0));
        assert_eq!(report.regressions, 0);
        assert_eq!(report.improvements, 1);
    }

    #[test]
    fn small_change_is_not_a_regression() {
        let report = compare_runs(&result(100.0, 10.0), &result(104.0, 10.2));
        assert_eq!(report.regressions, 0);
    }

    #[test]
    fn empty_comparison_has_clear_summary() {
        let report = RegressionReport {
            comparisons: Vec::new(),
            regressions: 0,
            improvements: 0,
        };
        assert!(format_summary(&report).contains("brak"));
    }
}
