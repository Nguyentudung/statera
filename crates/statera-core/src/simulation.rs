//! Deterministic experiment summaries; UI rendering is handled separately.
use crate::distributions::{DistributionError, DistributionSpec};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RunningMean {
    pub count: usize,
    pub estimate: f64,
}

pub fn running_mean(
    spec: DistributionSpec,
    count: usize,
    seed: u64,
) -> Result<Vec<RunningMean>, DistributionError> {
    let samples = spec.sample_seeded(count, seed)?;
    let mut output = Vec::with_capacity(samples.len());
    let mut mean = 0.0;
    for (index, sample) in samples.into_iter().enumerate() {
        mean += (sample - mean) / (index + 1) as f64;
        if !mean.is_finite() {
            return Err(DistributionError::NumericalOverflow);
        }
        output.push(RunningMean {
            count: index + 1,
            estimate: mean,
        });
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seeded_experiment_is_reproducible() {
        let spec = DistributionSpec::Normal {
            mean: 2.0,
            std_dev: 1.0,
        };
        let a = running_mean(spec, 1000, 42).unwrap();
        let b = running_mean(spec, 1000, 42).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.len(), 1000);
        assert!((a.last().unwrap().estimate - 2.0).abs() < 0.1);
    }
    #[test]
    fn zero_samples_is_empty() {
        assert!(
            running_mean(DistributionSpec::Poisson { lambda: 2.0 }, 0, 1)
                .unwrap()
                .is_empty()
        );
    }
}
