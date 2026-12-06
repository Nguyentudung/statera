//! Validated probability models and plot data, independent of the desktop UI.
use rand::SeedableRng;
use rand::distr::Distribution as RandomDistribution;
use rand::rngs::StdRng;
use statrs::distribution::{
    Binomial, Continuous, ContinuousCDF, Discrete, DiscreteCDF, Normal, Poisson, Uniform,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DistributionSpec {
    Normal { mean: f64, std_dev: f64 },
    Uniform { lower: f64, upper: f64 },
    Binomial { trials: u64, probability: f64 },
    Poisson { lambda: f64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistributionError {
    InvalidParameter,
    InvalidRange,
    NonFiniteInput,
    WrongMeasure,
    TooManySamples,
    NumericalOverflow,
}

impl std::fmt::Display for DistributionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::InvalidParameter => "invalid distribution parameter",
                Self::InvalidRange => "invalid interval or plot range",
                Self::NonFiniteInput => "input must be finite",
                Self::WrongMeasure => "use PDF for continuous or PMF for discrete distributions",
                Self::TooManySamples => "sample count is outside the supported range",
                Self::NumericalOverflow => "result exceeds floating-point range",
            }
        )
    }
}
impl std::error::Error for DistributionError {}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlotSample {
    pub x: f64,
    pub density_or_mass: f64,
    pub cdf: f64,
}

impl DistributionSpec {
    pub fn validate(self) -> Result<Self, DistributionError> {
        let valid = match self {
            Self::Normal { mean, std_dev } => {
                mean.is_finite() && std_dev.is_finite() && std_dev > 0.0
            }
            Self::Uniform { lower, upper } => {
                lower.is_finite()
                    && upper.is_finite()
                    && lower < upper
                    && (upper - lower).is_finite()
            }
            Self::Binomial { probability, .. } => {
                probability.is_finite() && (0.0..=1.0).contains(&probability)
            }
            Self::Poisson { lambda } => lambda.is_finite() && lambda > 0.0,
        };
        valid
            .then_some(self)
            .ok_or(DistributionError::InvalidParameter)
    }

    pub fn is_discrete(self) -> bool {
        matches!(self, Self::Binomial { .. } | Self::Poisson { .. })
    }

    pub fn mean(self) -> Result<f64, DistributionError> {
        self.validate()?;
        let result = match self {
            Self::Normal { mean, .. } => mean,
            Self::Uniform { lower, upper } => lower / 2.0 + upper / 2.0,
            Self::Binomial {
                trials,
                probability,
            } => trials as f64 * probability,
            Self::Poisson { lambda } => lambda,
        };
        result
            .is_finite()
            .then_some(result)
            .ok_or(DistributionError::NumericalOverflow)
    }

    pub fn variance(self) -> Result<f64, DistributionError> {
        self.validate()?;
        let result = match self {
            Self::Normal { std_dev, .. } => std_dev * std_dev,
            Self::Uniform { lower, upper } => (upper - lower).powi(2) / 12.0,
            Self::Binomial {
                trials,
                probability,
            } => trials as f64 * probability * (1.0 - probability),
            Self::Poisson { lambda } => lambda,
        };
        result
            .is_finite()
            .then_some(result)
            .ok_or(DistributionError::NumericalOverflow)
    }

    pub fn pdf(self, x: f64) -> Result<f64, DistributionError> {
        self.validate()?;
        if !x.is_finite() {
            return Err(DistributionError::NonFiniteInput);
        }
        match self {
            Self::Normal { mean, std_dev } => Ok(Normal::new(mean, std_dev)
                .map_err(|_| DistributionError::InvalidParameter)?
                .pdf(x)),
            Self::Uniform { lower, upper } => Ok(Uniform::new(lower, upper)
                .map_err(|_| DistributionError::InvalidParameter)?
                .pdf(x)),
            _ => Err(DistributionError::WrongMeasure),
        }
    }

    pub fn pmf(self, k: u64) -> Result<f64, DistributionError> {
        self.validate()?;
        match self {
            Self::Binomial {
                trials,
                probability,
            } => Ok(Binomial::new(probability, trials)
                .map_err(|_| DistributionError::InvalidParameter)?
                .pmf(k)),
            Self::Poisson { lambda } => Ok(Poisson::new(lambda)
                .map_err(|_| DistributionError::InvalidParameter)?
                .pmf(k)),
            _ => Err(DistributionError::WrongMeasure),
        }
    }

    pub fn cdf(self, x: f64) -> Result<f64, DistributionError> {
        self.validate()?;
        if x.is_nan() {
            return Err(DistributionError::NonFiniteInput);
        }
        match self {
            Self::Normal { mean, std_dev } => Ok(Normal::new(mean, std_dev)
                .map_err(|_| DistributionError::InvalidParameter)?
                .cdf(x)),
            Self::Uniform { lower, upper } => Ok(Uniform::new(lower, upper)
                .map_err(|_| DistributionError::InvalidParameter)?
                .cdf(x)),
            Self::Binomial {
                trials,
                probability,
            } => {
                if x < 0.0 {
                    return Ok(0.0);
                }
                if x >= trials as f64 {
                    return Ok(1.0);
                }
                Ok(Binomial::new(probability, trials)
                    .map_err(|_| DistributionError::InvalidParameter)?
                    .cdf(x.floor() as u64))
            }
            Self::Poisson { lambda } => {
                if x < 0.0 {
                    return Ok(0.0);
                }
                if x >= u64::MAX as f64 {
                    return Ok(1.0);
                }
                Ok(Poisson::new(lambda)
                    .map_err(|_| DistributionError::InvalidParameter)?
                    .cdf(x.floor() as u64))
            }
        }
    }

    /// Inclusive bounds for discrete variables; ordinary interval bounds for continuous variables.
    pub fn interval_probability(self, lower: f64, upper: f64) -> Result<f64, DistributionError> {
        self.validate()?;
        if !lower.is_finite() || !upper.is_finite() {
            return Err(DistributionError::NonFiniteInput);
        }
        if lower > upper {
            return Err(DistributionError::InvalidRange);
        }
        let left = if self.is_discrete() {
            self.cdf(lower.ceil() - 1.0)?
        } else {
            self.cdf(lower)?
        };
        Ok((self.cdf(upper)? - left).clamp(0.0, 1.0))
    }

    pub fn sample_seeded(self, count: usize, seed: u64) -> Result<Vec<f64>, DistributionError> {
        self.validate()?;
        if count > 1_000_000 {
            return Err(DistributionError::TooManySamples);
        }
        let mut rng = StdRng::seed_from_u64(seed);
        let mut out = Vec::with_capacity(count);
        match self {
            Self::Normal { mean, std_dev } => {
                let d = rand_distr::Normal::new(mean, std_dev)
                    .map_err(|_| DistributionError::InvalidParameter)?;
                for _ in 0..count {
                    out.push(d.sample(&mut rng));
                }
            }
            Self::Uniform { lower, upper } => {
                let d = rand::distr::Uniform::new(lower, upper)
                    .map_err(|_| DistributionError::InvalidParameter)?;
                for _ in 0..count {
                    out.push(d.sample(&mut rng));
                }
            }
            Self::Binomial {
                trials,
                probability,
            } => {
                let d = rand_distr::Binomial::new(trials, probability)
                    .map_err(|_| DistributionError::InvalidParameter)?;
                for _ in 0..count {
                    out.push(d.sample(&mut rng) as f64);
                }
            }
            Self::Poisson { lambda } => {
                let d = rand_distr::Poisson::new(lambda)
                    .map_err(|_| DistributionError::InvalidParameter)?;
                for _ in 0..count {
                    out.push(d.sample(&mut rng));
                }
            }
        }
        Ok(out)
    }

    pub fn plot_samples(
        self,
        lower: f64,
        upper: f64,
        count: usize,
    ) -> Result<Vec<PlotSample>, DistributionError> {
        self.validate()?;
        if !lower.is_finite() || !upper.is_finite() {
            return Err(DistributionError::NonFiniteInput);
        }
        if lower >= upper {
            return Err(DistributionError::InvalidRange);
        }
        if !(2..=4096).contains(&count) {
            return Err(DistributionError::TooManySamples);
        }
        let mut out = Vec::with_capacity(count);
        if self.is_discrete() {
            let start = lower.ceil().max(0.0) as u64;
            let end = upper.floor().max(0.0) as u64;
            if end >= start && end - start < count as u64 {
                for k in start..=end {
                    out.push(PlotSample {
                        x: k as f64,
                        density_or_mass: self.pmf(k)?,
                        cdf: self.cdf(k as f64)?,
                    });
                }
            } else if end >= start {
                let stride = (end - start) as f64 / (count - 1) as f64;
                for i in 0..count {
                    let k = (start as f64 + i as f64 * stride).round() as u64;
                    out.push(PlotSample {
                        x: k as f64,
                        density_or_mass: self.pmf(k)?,
                        cdf: self.cdf(k as f64)?,
                    });
                }
            }
        } else {
            let step = (upper - lower) / (count - 1) as f64;
            for i in 0..count {
                let x = lower + i as f64 * step;
                out.push(PlotSample {
                    x,
                    density_or_mass: self.pdf(x)?,
                    cdf: self.cdf(x)?,
                });
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normal_and_uniform() {
        let n = DistributionSpec::Normal {
            mean: 0.0,
            std_dev: 1.0,
        };
        assert!((n.pdf(0.0).unwrap() - 0.3989422804).abs() < 1e-8);
        assert!((n.cdf(0.0).unwrap() - 0.5).abs() < 1e-12);
        assert!((n.interval_probability(-1.0, 1.0).unwrap() - 0.682689492).abs() < 1e-6);
        let u = DistributionSpec::Uniform {
            lower: -2.0,
            upper: 2.0,
        };
        assert_eq!(u.pdf(0.0).unwrap(), 0.25);
        assert_eq!(u.variance().unwrap(), 4.0 / 3.0);
    }
    #[test]
    fn discrete_intervals_and_degenerate_binomial() {
        let b = DistributionSpec::Binomial {
            trials: 10,
            probability: 0.5,
        };
        assert!((b.pmf(5).unwrap() - 0.24609375).abs() < 1e-12);
        assert!((b.interval_probability(5.0, 5.0).unwrap() - b.pmf(5).unwrap()).abs() < 1e-12);
        let zero = DistributionSpec::Binomial {
            trials: 0,
            probability: 0.5,
        };
        assert_eq!(zero.pmf(0).unwrap(), 1.0);
        let p = DistributionSpec::Poisson { lambda: 2.0 };
        assert!((p.pmf(0).unwrap() - (-2.0f64).exp()).abs() < 1e-12);
    }
    #[test]
    fn invalid_and_seeded_samples() {
        assert!(
            DistributionSpec::Normal {
                mean: 0.0,
                std_dev: 0.0
            }
            .validate()
            .is_err()
        );
        assert!(
            DistributionSpec::Poisson {
                lambda: f64::INFINITY
            }
            .validate()
            .is_err()
        );
        let n = DistributionSpec::Normal {
            mean: 1.0,
            std_dev: 2.0,
        };
        assert!(n.pdf(f64::NAN).is_err());
        assert_eq!(
            n.sample_seeded(20, 42).unwrap(),
            n.sample_seeded(20, 42).unwrap()
        );
        let samples = n.plot_samples(-6.0, 6.0, 256).unwrap();
        assert_eq!(samples.len(), 256);
        assert!(samples.windows(2).all(|pair| pair[0].cdf <= pair[1].cdf));
    }
}
