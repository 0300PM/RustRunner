use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardPoint {
    pub label: String,
    pub value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceDashboard {
    pub runs: usize,
    pub languages: Vec<String>,
    pub avg_execution_ms: f64,
    pub avg_memory_mb: f64,
    pub peak_memory_mb: f64,
    pub failure_rate_percent: f64,
    pub by_language: Vec<DashboardPoint>,
}

pub fn build(records: &[crate::database::RunRecord]) -> PerformanceDashboard {
    let runs = records.len();
    if runs == 0 {
        return PerformanceDashboard {
            runs: 0,
            languages: Vec::new(),
            avg_execution_ms: 0.0,
            avg_memory_mb: 0.0,
            peak_memory_mb: 0.0,
            failure_rate_percent: 0.0,
            by_language: Vec::new(),
        };
    }

    let mut total_ms = 0.0;
    let mut total_mem = 0.0;
    let mut peak = 0.0f64;
    let mut failures = 0usize;
    let mut languages: Vec<String> = Vec::new();
    let mut per_language: std::collections::BTreeMap<String, (f64, usize)> = std::collections::BTreeMap::new();

    for record in records {
        total_ms += record.execution_time_ms;
        total_mem += record.memory_mb;
        peak = peak.max(record.memory_mb);
        if record.exit_code != Some(0) {
            failures += 1;
        }
        if !languages.contains(&record.language) {
            languages.push(record.language.clone());
        }
        let entry = per_language.entry(record.language.clone()).or_insert((0.0, 0));
        entry.0 += record.execution_time_ms;
        entry.1 += 1;
    }

    let by_language = per_language
        .into_iter()
        .map(|(language, (sum, count))| DashboardPoint {
            label: language,
            value: if count > 0 { sum / count as f64 } else { 0.0 },
        })
        .collect();

    PerformanceDashboard {
        runs,
        languages,
        avg_execution_ms: total_ms / runs as f64,
        avg_memory_mb: total_mem / runs as f64,
        peak_memory_mb: peak,
        failure_rate_percent: (failures as f64 / runs as f64) * 100.0,
        by_language,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(language: &str, ms: f64, mem: f64, code: Option<i32>) -> crate::database::RunRecord {
        crate::database::RunRecord {
            id: "x".into(),
            created_at: "2026-01-01T00:00:00Z".into(),
            language: language.into(),
            file_name: "main".into(),
            compile_time_ms: 0.0,
            execution_time_ms: ms,
            memory_mb: mem,
            exit_code: code,
            stdout: String::new(),
            stderr: String::new(),
        }
    }

    #[test]
    fn empty_history_gives_zeroed_dashboard() {
        let dashboard = build(&[]);
        assert_eq!(dashboard.runs, 0);
        assert_eq!(dashboard.avg_execution_ms, 0.0);
    }

    #[test]
    fn aggregates_averages_and_failures() {
        let records = vec![
            record("python", 10.0, 5.0, Some(0)),
            record("python", 20.0, 15.0, Some(1)),
            record("rust", 30.0, 25.0, Some(0)),
        ];
        let dashboard = build(&records);
        assert_eq!(dashboard.runs, 3);
        assert!((dashboard.avg_execution_ms - 20.0).abs() < 0.01);
        assert!((dashboard.avg_memory_mb - 15.0).abs() < 0.01);
        assert!((dashboard.peak_memory_mb - 25.0).abs() < 0.01);
        assert!((dashboard.failure_rate_percent - 33.333).abs() < 0.1);
        assert_eq!(dashboard.languages.len(), 2);
    }

    #[test]
    fn per_language_average_is_correct() {
        let records = vec![record("python", 10.0, 1.0, Some(0)), record("python", 30.0, 1.0, Some(0))];
        let dashboard = build(&records);
        let python = dashboard
            .by_language
            .iter()
            .find(|p| p.label == "python")
            .expect("python");
        assert!((python.value - 20.0).abs() < 0.01);
    }
}
