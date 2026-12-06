# Statera roadmap

## Implemented

- Native dark/light GPUI shell with persisted theme selection.
- Overview of current model and sample.
- Interactive two-branch Bayes calculator.
- Distribution Lab for Normal, Uniform, Binomial, and Poisson models with PDF/PMF, CDF, interval probabilities, moments, formulas, and seeded random samples.
- Statistical Analysis with descriptive statistics and a 20-bin histogram of a seeded sample.
- Simulation Lab with configurable draw count, running mean, theoretical reference, and repeatable seeds.
- UI-independent Rust computational modules and mathematical unit tests.

## Next slices

1. Direct parameter/data entry, CSV import, quantile and tail probability controls, selected interval shading, and stronger UI interaction tests.
2. Richer descriptive analysis: quartiles, covariance, correlation, box plots and scatter plots.
3. More probability models: Bernoulli, Exponential, Student's t, Chi-square and Gamma.
4. Cancellable Monte Carlo jobs, LLN/CLT experiments and simulation export with algorithm/seed metadata.
5. Statistical Inference after data workflows mature: confidence intervals, tests, regression and diagnostics. The navigation entry remains inactive until then.
6. Full cross-platform UI and package verification in CI before a Statera release is published.
