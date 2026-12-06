//! Finite-data descriptive statistics with stable one-pass variance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatisticsError {
    Empty,
    NonFinite,
    NumericalOverflow,
    InvalidBinCount,
}
impl std::fmt::Display for StatisticsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::Empty => "data set is empty",
                Self::NonFinite => "data contains a non-finite value",
                Self::NumericalOverflow => "statistical result exceeds floating-point range",
                Self::InvalidBinCount => "histogram bin count must be between 1 and 4096",
            }
        )
    }
}
impl std::error::Error for StatisticsError {}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub mean: f64,
    pub median: f64,
    pub population_variance: f64,
    pub sample_variance: Option<f64>,
    pub minimum: f64,
    pub maximum: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HistogramBin {
    pub lower: f64,
    pub upper: f64,
    pub count: usize,
}

/// Equal-width bins over finite data. The final bin includes the maximum.
pub fn histogram(values: &[f64], bin_count: usize) -> Result<Vec<HistogramBin>, StatisticsError> {
    let summary = summarize(values)?;
    if !(1..=4096).contains(&bin_count) {
        return Err(StatisticsError::InvalidBinCount);
    }
    let width = if summary.minimum == summary.maximum {
        1.0
    } else {
        (summary.maximum - summary.minimum) / bin_count as f64
    };
    if !width.is_finite() || width <= 0.0 {
        return Err(StatisticsError::NumericalOverflow);
    }
    let mut bins = (0..bin_count)
        .map(|i| HistogramBin {
            lower: summary.minimum + i as f64 * width,
            upper: summary.minimum + (i + 1) as f64 * width,
            count: 0,
        })
        .collect::<Vec<_>>();
    for &value in values {
        let index = (((value - summary.minimum) / width) as usize).min(bin_count - 1);
        bins[index].count += 1;
    }
    Ok(bins)
}

pub fn summarize(values: &[f64]) -> Result<Summary, StatisticsError> {
    if values.is_empty() {
        return Err(StatisticsError::Empty);
    }
    if values.iter().any(|x| !x.is_finite()) {
        return Err(StatisticsError::NonFinite);
    }
    let mut mean = 0.0;
    let mut m2 = 0.0;
    let mut minimum = f64::INFINITY;
    let mut maximum = f64::NEG_INFINITY;
    for (i, &x) in values.iter().enumerate() {
        minimum = minimum.min(x);
        maximum = maximum.max(x);
        let delta = x - mean;
        mean += delta / (i + 1) as f64;
        m2 += delta * (x - mean);
    }
    if !mean.is_finite() || !m2.is_finite() {
        return Err(StatisticsError::NumericalOverflow);
    }
    let mut ordered = values.to_vec();
    ordered.sort_by(f64::total_cmp);
    let mid = ordered.len() / 2;
    let median = if ordered.len().is_multiple_of(2) {
        ordered[mid - 1] / 2.0 + ordered[mid] / 2.0
    } else {
        ordered[mid]
    };
    Ok(Summary {
        count: values.len(),
        mean,
        median,
        population_variance: m2 / values.len() as f64,
        sample_variance: (values.len() > 1).then(|| m2 / (values.len() - 1) as f64),
        minimum,
        maximum,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn basics() {
        let s = summarize(&[1.0, 2.0, 3.0, 4.0]).unwrap();
        assert_eq!(s.mean, 2.5);
        assert_eq!(s.median, 2.5);
        assert_eq!(s.population_variance, 1.25);
        assert!((s.sample_variance.unwrap() - 5.0 / 3.0).abs() < 1e-12);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(summarize(&[]), Err(StatisticsError::Empty));
        assert_eq!(summarize(&[f64::INFINITY]), Err(StatisticsError::NonFinite));
        assert_eq!(summarize(&[3.0]).unwrap().sample_variance, None);
        let s = summarize(&[1e12 + 1.0, 1e12 + 2.0, 1e12 + 3.0]).unwrap();
        assert!((s.population_variance - 2.0 / 3.0).abs() < 1e-8);
        assert_eq!(
            summarize(&[-1e308, 1e308]),
            Err(StatisticsError::NumericalOverflow)
        );
        assert_eq!(histogram(&[1.0], 0), Err(StatisticsError::InvalidBinCount));
        let bins = histogram(&[1.0, 2.0, 3.0, 4.0], 2).unwrap();
        assert_eq!(bins.iter().map(|bin| bin.count).sum::<usize>(), 4);
        assert_eq!(bins[1].count, 2);
    }
}
