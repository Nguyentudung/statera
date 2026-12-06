//! Finite probability calculations used by the Probability workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbabilityError {
    InvalidProbability,
    UndefinedCondition,
}
impl std::fmt::Display for ProbabilityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::InvalidProbability => "probabilities must be finite values from 0 to 1",
                Self::UndefinedCondition => "the conditioning event has zero probability",
            }
        )
    }
}
impl std::error::Error for ProbabilityError {}

fn check(p: f64) -> Result<f64, ProbabilityError> {
    if p.is_finite() && (0.0..=1.0).contains(&p) {
        Ok(p)
    } else {
        Err(ProbabilityError::InvalidProbability)
    }
}

/// P(A | B) from P(A), P(B | A), and P(B | not A).
pub fn bayes(prior: f64, likelihood: f64, false_positive: f64) -> Result<f64, ProbabilityError> {
    let (prior, likelihood, false_positive) =
        (check(prior)?, check(likelihood)?, check(false_positive)?);
    let evidence = prior * likelihood + (1.0 - prior) * false_positive;
    if evidence == 0.0 {
        return Err(ProbabilityError::UndefinedCondition);
    }
    Ok(prior * likelihood / evidence)
}

/// P(B) for the same two-branch event model.
pub fn total_probability(
    prior: f64,
    likelihood: f64,
    false_positive: f64,
) -> Result<f64, ProbabilityError> {
    let (prior, likelihood, false_positive) =
        (check(prior)?, check(likelihood)?, check(false_positive)?);
    Ok(prior * likelihood + (1.0 - prior) * false_positive)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bayes_reference_case() {
        let posterior = bayes(0.01, 0.99, 0.05).unwrap();
        assert!((posterior - 1.0 / 6.0).abs() < 1e-12);
        assert!((total_probability(0.01, 0.99, 0.05).unwrap() - 0.0594).abs() < 1e-12);
    }
    #[test]
    fn invalid_and_zero_evidence() {
        assert_eq!(
            bayes(0.5, 0.0, 0.0),
            Err(ProbabilityError::UndefinedCondition)
        );
        assert_eq!(
            bayes(f64::NAN, 0.5, 0.1),
            Err(ProbabilityError::InvalidProbability)
        );
        assert_eq!(
            bayes(1.1, 0.5, 0.1),
            Err(ProbabilityError::InvalidProbability)
        );
    }
}
