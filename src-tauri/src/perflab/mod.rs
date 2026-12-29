use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VariantConfig {
    pub label: String,
    pub compiler: String,
    pub flags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VariantResult {
    pub label: String,
    pub compile_time_ms: f64,
    pub median_ms: f64,
    pub min_ms: f64,
    pub max_ms: f64,
    pub peak_memory_mb: f64,
    pub success: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VariantComparison {
    pub baseline: String,
    pub variants: Vec<VariantResult>,
    pub fastest: Option<String>,
    pub summary: String,
}

pub fn build_command(variant: &VariantConfig, source: &str, output: &str) -> Vec<String> {
    let mut args = vec![variant.compiler.clone()];
    args.extend(variant.flags.iter().cloned());
    args.push(source.to_string());
    args.push("-o".to_string());
    args.push(output.to_string());
    args
}

pub fn compare(variants: Vec<VariantResult>) -> VariantComparison {
    let baseline = variants
        .first()
        .map(|v| v.label.clone())
        .unwrap_or_else(|| "brak".to_string());
    let fastest = variants
        .iter()
        .filter(|v| v.success)
        .min_by(|a, b| a.median_ms.partial_cmp(&b.median_ms).unwrap_or(std::cmp::Ordering::Equal))
        .map(|v| v.label.clone());
    let summary = match &fastest {
        Some(label) => {
            let best = variants
                .iter()
                .find(|v| &v.label == label)
                .map(|v| v.median_ms)
                .unwrap_or(0.0);
            let base = variants
                .first()
                .map(|v| v.median_ms)
                .unwrap_or(0.0);
            if base > 0.0 && best > 0.0 {
                let diff = (best - base) / base * 100.0;
                format!(
                    "najszybszy: {} ({:.2} ms), względem bazy: {:.1}%",
                    label, best, diff
                )
            } else {
                format!("najszybszy: {}", label)
            }
        }
        None => "brak udanych wariantów".to_string(),
    };
    VariantComparison {
        baseline,
        variants,
        fastest,
        summary,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn variant(label: &str, median: f64, success: bool) -> VariantResult {
        VariantResult {
            label: label.to_string(),
            compile_time_ms: 10.0,
            median_ms: median,
            min_ms: median,
            max_ms: median,
            peak_memory_mb: 1.0,
            success,
            error: None,
        }
    }

    #[test]
    fn builds_command_with_flags() {
        let config = VariantConfig {
            label: "O2".to_string(),
            compiler: "gcc".to_string(),
            flags: vec!["-O2".to_string()],
        };
        let command = build_command(&config, "main.c", "main_bin");
        assert_eq!(command, vec!["gcc", "-O2", "main.c", "-o", "main_bin"]);
    }

    #[test]
    fn picks_fastest_successful_variant() {
        let comparison = compare(vec![
            variant("O0", 100.0, true),
            variant("O2", 60.0, true),
            variant("broken", 1.0, false),
        ]);
        assert_eq!(comparison.fastest, Some("O2".to_string()));
        assert!(comparison.summary.contains("O2"));
    }

    #[test]
    fn reports_when_nothing_succeeded() {
        let comparison = compare(vec![variant("O0", 100.0, false)]);
        assert!(comparison.fastest.is_none());
        assert!(comparison.summary.contains("brak"));
    }
}
