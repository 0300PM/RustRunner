use serde::{Deserialize, Serialize};

use crate::core::error::{AppError, AppResult};
use crate::testlab::TestCase;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadTestConfig {
    pub cases: usize,
    pub concurrency: usize,
    pub timeout_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadTestReport {
    pub total: usize,
    pub passed: usize,
    pub failed: usize,
    pub avg_ms: f64,
    pub p95_ms: f64,
    pub max_ms: f64,
    pub pass_rate_percent: f64,
}

pub fn percentile(values: &mut [f64], p: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let index = ((values.len() - 1) as f64 * p).round() as usize;
    values[index.min(values.len() - 1)]
}

pub fn summarize(durations: &[f64], passed: usize) -> LoadTestReport {
    let total = durations.len();
    let mut sorted = durations.to_vec();
    let avg_ms = if total > 0 {
        durations.iter().sum::<f64>() / total as f64
    } else {
        0.0
    };
    LoadTestReport {
        total,
        passed,
        failed: total.saturating_sub(passed),
        avg_ms,
        p95_ms: percentile(&mut sorted, 0.95),
        max_ms: sorted.last().copied().unwrap_or(0.0),
        pass_rate_percent: if total > 0 {
            (passed as f64 / total as f64) * 100.0
        } else {
            0.0
        },
    }
}

pub fn validate(config: &LoadTestConfig) -> AppResult<()> {
    if config.cases == 0 {
        return Err(AppError::Other("test obciążeniowy bez przypadków".into()));
    }
    if config.concurrency == 0 {
        return Err(AppError::Other("zerowa współbieżność".into()));
    }
    Ok(())
}

pub fn expand_cases(cases: &[TestCase], config: &LoadTestConfig) -> Vec<TestCase> {
    if cases.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(config.cases);
    for index in 0..config.cases {
        let mut case = cases[index % cases.len()].clone();
        case.name = format!("{}-{}", case.name, index + 1);
        out.push(case);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentile_of_sorted_values() {
        let mut values = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        assert_eq!(percentile(&mut values, 0.5), 3.0);
        assert_eq!(percentile(&mut values, 0.95), 5.0);
    }

    #[test]
    fn summarize_reports_pass_rate() {
        let report = summarize(&[10.0, 20.0, 30.0, 40.0], 3);
        assert_eq!(report.total, 4);
        assert_eq!(report.failed, 1);
        assert!((report.avg_ms - 25.0).abs() < 0.01);
        assert!((report.pass_rate_percent - 75.0).abs() < 0.01);
        assert_eq!(report.max_ms, 40.0);
    }

    #[test]
    fn rejects_zero_cases() {
        let config = LoadTestConfig {
            cases: 0,
            concurrency: 1,
            timeout_ms: 1000,
        };
        assert!(validate(&config).is_err());
    }

    #[test]
    fn expands_cases_by_repetition() {
        let cases = vec![TestCase {
            name: "sample".into(),
            args: vec![],
            input: String::new(),
            expected_output: String::new(),
            timeout_ms: None,
            memory_limit_mb: None,
        }];
        let config = LoadTestConfig {
            cases: 5,
            concurrency: 2,
            timeout_ms: 1000,
        };
        let expanded = expand_cases(&cases, &config);
        assert_eq!(expanded.len(), 5);
        assert_eq!(expanded[4].name, "sample-5");
    }
}
