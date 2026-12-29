use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Anomaly {
    pub index: usize,
    pub value_ms: f64,
    pub z_score: f64,
    pub direction: String,
}

pub fn detect(samples: &[f64]) -> Vec<Anomaly> {
    let count = samples.len();
    if count < 3 {
        return Vec::new();
    }
    samples
        .iter()
        .enumerate()
        .filter_map(|(index, value)| {
            let others: Vec<f64> = samples
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != index)
                .map(|(_, v)| *v)
                .collect();
            let mean = others.iter().sum::<f64>() / others.len() as f64;
            let variance = others
                .iter()
                .map(|v| (v - mean).powi(2))
                .sum::<f64>()
                / others.len() as f64;
            let std_dev = variance.sqrt();
            if std_dev <= f64::EPSILON {
                return None;
            }
            let z = (value - mean) / std_dev;
            if z.abs() >= 3.0 {
                Some(Anomaly {
                    index,
                    value_ms: *value,
                    z_score: z,
                    direction: if z > 0.0 {
                        "slow".to_string()
                    } else {
                        "fast".to_string()
                    },
                })
            } else {
                None
            }
        })
        .collect()
}

pub fn is_anomalous(samples: &[f64]) -> bool {
    !detect(samples).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_single_outlier() {
        let samples = [10.0, 10.1, 9.9, 10.0, 10.2, 60.0];
        let anomalies = detect(&samples);
        assert_eq!(anomalies.len(), 1);
        assert_eq!(anomalies[0].index, 5);
        assert_eq!(anomalies[0].direction, "slow");
    }

    #[test]
    fn stable_samples_have_no_anomalies() {
        let samples = [5.0, 5.1, 4.9, 5.0];
        assert!(detect(&samples).is_empty());
    }

    #[test]
    fn short_series_is_ignored() {
        assert!(detect(&[1.0, 100.0]).is_empty());
    }
}
