use serde::{Deserialize, Serialize};

use crate::core::error::AppResult;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendPoint {
    pub label: String,
    pub median_ms: f64,
    pub peak_memory_mb: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendReport {
    pub language: String,
    pub file_name: String,
    pub points: Vec<TrendPoint>,
    pub direction: String,
    pub change_percent: f64,
}

pub fn build_trend(language: &str, file_name: &str, mut points: Vec<TrendPoint>) -> TrendReport {
    points.sort_by(|a, b| a.label.cmp(&b.label));
    let change_percent = match (points.first(), points.last()) {
        (Some(first), Some(last)) if first.median_ms > 0.0 => {
            ((last.median_ms - first.median_ms) / first.median_ms) * 100.0
        }
        _ => 0.0,
    };
    let direction = if points.len() < 2 {
        "brak danych do porównania".to_string()
    } else if change_percent > 5.0 {
        "pogorszenie".to_string()
    } else if change_percent < -5.0 {
        "poprawa".to_string()
    } else {
        "bez zmian".to_string()
    };
    TrendReport {
        language: language.to_string(),
        file_name: file_name.to_string(),
        points,
        direction,
        change_percent,
    }
}

pub fn record_trend(path: &std::path::Path, report: &TrendReport) -> AppResult<()> {
    let mut existing: Vec<TrendReport> = if path.exists() {
        let text = std::fs::read_to_string(path)?;
        serde_json::from_str(&text).unwrap_or_default()
    } else {
        Vec::new()
    };
    existing.push(report.clone());
    if existing.len() > 200 {
        existing.drain(0..existing.len() - 200);
    }
    let text = serde_json::to_string_pretty(&existing).map_err(crate::core::error::AppError::Serde)?;
    std::fs::write(path, text)?;
    Ok(())
}

pub fn load_trends(path: &std::path::Path) -> Vec<TrendReport> {
    if !path.exists() {
        return Vec::new();
    }
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(label: &str, median: f64) -> TrendPoint {
        TrendPoint {
            label: label.to_string(),
            median_ms: median,
            peak_memory_mb: 1.0,
        }
    }

    #[test]
    fn detects_worsening() {
        let report = build_trend("python", "main.py", vec![point("2026-01-01", 10.0), point("2026-01-02", 20.0)]);
        assert_eq!(report.direction, "pogorszenie");
        assert!((report.change_percent - 100.0).abs() < 0.01);
    }

    #[test]
    fn detects_improvement() {
        let report = build_trend("python", "main.py", vec![point("a", 20.0), point("b", 10.0)]);
        assert_eq!(report.direction, "poprawa");
    }

    #[test]
    fn single_point_has_no_direction() {
        let report = build_trend("python", "main.py", vec![point("a", 10.0)]);
        assert_eq!(report.direction, "brak danych do porównania");
    }

    #[test]
    fn records_and_loads_trends() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("trends.json");
        let report = build_trend("python", "main.py", vec![point("a", 10.0), point("b", 12.0)]);
        record_trend(&path, &report).expect("record");
        assert_eq!(load_trends(&path).len(), 1);
    }
}
