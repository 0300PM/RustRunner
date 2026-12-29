use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::core::error::{AppError, AppResult};
use crate::core::executor;
use crate::process::ProcessRegistry;
use crate::runners::Language;

pub mod anomaly;
pub mod trend;

pub use anomaly::{Anomaly, detect as detect_anomalies};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkRequest {
    pub language: String,
    pub code: String,
    pub file_name: Option<String>,
    pub args: Vec<String>,
    pub stdin: String,
    pub repetitions: u32,
    pub warmup_runs: u32,
    pub delay_ms: u64,
    pub timeout_ms: u64,
    pub memory_limit_mb: u64,
    pub sandbox: bool,
    pub security_profile: Option<String>,
}

impl Default for BenchmarkRequest {
    fn default() -> Self {
        Self {
            language: "python".to_string(),
            code: String::new(),
            file_name: None,
            args: Vec::new(),
            stdin: String::new(),
            repetitions: 10,
            warmup_runs: 0,
            delay_ms: 0,
            timeout_ms: 10_000,
            memory_limit_mb: 512,
            sandbox: true,
            security_profile: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkStats {
    pub runs: u32,
    pub failures: u32,
    pub compile_time_ms: f64,
    pub avg_ms: f64,
    pub min_ms: f64,
    pub max_ms: f64,
    pub median_ms: f64,
    pub std_dev_ms: f64,
    pub peak_memory_mb: f64,
    pub avg_cpu_percent: f64,
    pub exit_code: Option<i32>,
    pub anomalies: Vec<Anomaly>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkResult {
    pub language: String,
    pub file_name: String,
    pub stats: BenchmarkStats,
    pub samples_ms: Vec<f64>,
    pub error: Option<String>,
}

pub fn compute_stats(samples: &[f64], failures: u32) -> BenchmarkStats {
    let mut sorted = samples.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let count = sorted.len();
    let avg = if count == 0 {
        0.0
    } else {
        sorted.iter().sum::<f64>() / count as f64
    };
    let median = if count == 0 {
        0.0
    } else if count % 2 == 0 {
        (sorted[count / 2 - 1] + sorted[count / 2]) / 2.0
    } else {
        sorted[count / 2]
    };
    let variance = if count == 0 {
        0.0
    } else {
        sorted.iter().map(|v| (v - avg).powi(2)).sum::<f64>() / count as f64
    };
    BenchmarkStats {
        runs: count as u32,
        failures,
        compile_time_ms: 0.0,
        avg_ms: avg,
        min_ms: sorted.first().copied().unwrap_or(0.0),
        max_ms: sorted.last().copied().unwrap_or(0.0),
        median_ms: median,
        std_dev_ms: variance.sqrt(),
        peak_memory_mb: 0.0,
        avg_cpu_percent: 0.0,
        exit_code: None,
        anomalies: Vec::new(),
    }
}

pub async fn run_benchmark(
    registry: Arc<ProcessRegistry>,
    request: BenchmarkRequest,
    compiler_paths: &std::collections::HashMap<String, String>,
) -> AppResult<BenchmarkResult> {
    let language = Language::from_id(&request.language)?;
    let artifacts = executor::prepare(
        language,
        &request.code,
        request.file_name.as_deref(),
        compiler_paths,
    )?;
    let compile = executor::compile_artifacts(&artifacts).await?;

    if let Some(ref compile_output) = compile {
        if !compile_output.success {
            return Err(AppError::CompileFailed(compile_output.stderr.clone()));
        }
    }

    let compile_time_ms = compile.as_ref().map(|c| c.duration_ms).unwrap_or(0.0);
    let profile = request
        .security_profile
        .as_deref()
        .and_then(crate::security::SecurityProfile::from_id);
    let repetitions = request.repetitions.clamp(1, 1000);
    let warmup_runs = request.warmup_runs.min(repetitions);

    for _ in 0..warmup_runs {
        let mut args = artifacts.plan.runtime_args.clone();
        args.extend(request.args.clone());
        let _ = crate::process::execute(
            registry.clone(),
            crate::process::CommandSpec {
                program: &artifacts.plan.runtime_program,
                args: &args,
                cwd: artifacts.temp_dir.path(),
                stdin: Some(&request.stdin),
                timeout_ms: request.timeout_ms,
                memory_limit_mb: request.memory_limit_mb,
                sandbox: request.sandbox,
                security_profile: profile,
            },
        )
        .await?;
    }

    let mut samples = Vec::with_capacity(repetitions as usize);
    let mut failures = 0u32;
    let mut peak_memory = 0.0_f64;
    let mut cpu_total = 0.0_f64;
    let mut last_exit_code = None;

    for index in 0..repetitions {
        if index > 0 && request.delay_ms > 0 {
            tokio::time::sleep(std::time::Duration::from_millis(request.delay_ms)).await;
        }
        let mut args = artifacts.plan.runtime_args.clone();
        args.extend(request.args.clone());
        let (output, _) = crate::process::execute(
            registry.clone(),
            crate::process::CommandSpec {
                program: &artifacts.plan.runtime_program,
                args: &args,
                cwd: artifacts.temp_dir.path(),
                stdin: Some(&request.stdin),
                timeout_ms: request.timeout_ms,
                memory_limit_mb: request.memory_limit_mb,
                sandbox: request.sandbox,
                security_profile: profile,
            },
        )
        .await?;

        if output.exit_code != Some(0) || output.timed_out || output.cancelled {
            failures += 1;
        }
        samples.push(output.duration_ms);
        peak_memory = peak_memory.max(output.peak_memory_mb);
        cpu_total += output.avg_cpu_percent;
        last_exit_code = output.exit_code;
    }

    let mut stats = compute_stats(&samples, failures);
    stats.anomalies = anomaly::detect(&samples);
    stats.compile_time_ms = compile_time_ms;
    stats.peak_memory_mb = peak_memory;
    stats.avg_cpu_percent = cpu_total / repetitions as f64;
    stats.exit_code = last_exit_code;

    Ok(BenchmarkResult {
        language: language.id().to_string(),
        file_name: artifacts
            .source_path
            .file_name()
            .map(|f| f.to_string_lossy().to_string())
            .unwrap_or_default(),
        stats,
        samples_ms: samples,
        error: None,
    })
}

pub fn export_csv(results: &[BenchmarkResult]) -> String {
    let mut out = String::from(
        "language,file,runs,failures,compile_ms,avg_ms,min_ms,max_ms,median_ms,std_dev_ms,peak_memory_mb,avg_cpu_percent\n",
    );
    for r in results {
        let s = &r.stats;
        out.push_str(&format!(
            "{},{},{},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3}\n",
            r.language,
            r.file_name,
            s.runs,
            s.failures,
            s.compile_time_ms,
            s.avg_ms,
            s.min_ms,
            s.max_ms,
            s.median_ms,
            s.std_dev_ms,
            s.peak_memory_mb,
            s.avg_cpu_percent
        ));
    }
    out
}

pub fn export_json(results: &[BenchmarkResult]) -> AppResult<String> {
    serde_json::to_string_pretty(results).map_err(AppError::Serde)
}

pub fn export_html(results: &[BenchmarkResult]) -> String {
    let mut rows = String::new();
    for r in results {
        let s = &r.stats;
        rows.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{}</td><td>{:.3}</td><td>{:.3}</td><td>{:.3}</td><td>{:.3}</td><td>{:.3}</td><td>{:.3}</td><td>{:.3}</td></tr>",
            r.language, r.file_name, s.runs, s.compile_time_ms, s.avg_ms, s.min_ms, s.max_ms, s.median_ms, s.std_dev_ms, s.peak_memory_mb
        ));
    }
    format!(
        "<!doctype html><html lang=\"pl\"><head><meta charset=\"utf-8\"><title>RustRunner — raport benchmarku</title><style>body{{font-family:system-ui,sans-serif;background:#0f1117;color:#e6e8ee;padding:32px}}table{{border-collapse:collapse;width:100%}}th,td{{border:1px solid #2a2f3a;padding:8px;text-align:left}}th{{background:#171b24}}</style></head><body><h1>Raport benchmarku RustRunner</h1><table><thead><tr><th>Język</th><th>Plik</th><th>Powtórzenia</th><th>Kompilacja (ms)</th><th>Średnia (ms)</th><th>Min (ms)</th><th>Max (ms)</th><th>Mediana (ms)</th><th>Odch. std.</th><th>Pamięć (MB)</th></tr></thead><tbody>{rows}</tbody></table></body></html>"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_are_computed_correctly() {
        let stats = compute_stats(&[10.0, 20.0, 30.0, 40.0], 0);
        assert_eq!(stats.avg_ms, 25.0);
        assert_eq!(stats.median_ms, 25.0);
        assert_eq!(stats.min_ms, 10.0);
        assert_eq!(stats.max_ms, 40.0);
        assert!(stats.std_dev_ms > 0.0);
    }

    #[test]
    fn csv_contains_header_and_row() {
        let result = BenchmarkResult {
            language: "python".into(),
            file_name: "main.py".into(),
            stats: compute_stats(&[1.0], 0),
            samples_ms: vec![1.0],
            error: None,
        };
        let csv = export_csv(&[result]);
        assert!(csv.starts_with("language,file"));
        assert!(csv.contains("python,main.py"));
    }
}
