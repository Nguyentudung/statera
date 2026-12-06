# Statera

**Probability · Statistics · Simulation**

Statera is a Rust-native desktop workbench for probability models, descriptive analysis, and reproducible numerical experiments. The computational core is independent of GPUI.

Version: **0.0.2**.

## Workspaces

- **Overview:** current model, theoretical mean, sample mean, and experiment size.
- **Probability:** interactive Bayes calculator with prior, likelihood, false-positive rate, evidence, and posterior.
- **Distribution Lab:** Normal, Uniform, Binomial, and Poisson models; parameter controls, PDF/PMF, CDF, interval probability, moments, formulas, and seeded sampling.
- **Statistical Analysis:** 20-bin histogram and descriptive summary of a seeded sample.
- **Simulation Lab:** running sample mean versus theoretical mean, configurable draw count, and repeatable seeds.

Statistical Inference is planned and has no active workspace yet. Dataset import, arbitrary parameter entry, and additional models are not implemented.

## Build and run

```sh
cargo run -p statera-desktop
cargo run -p statera-desktop -- --version
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

On Linux, GPUI 0.2.2 currently uses X11/XWayland and requires `DISPLAY`. The current version has been launched and visually inspected on Ubuntu GNOME/XWayland. Windows and macOS packaging remains subject to GitHub Actions verification.

The hamburger menu switches between **Dark** and **Light** without restarting. The preference is stored under `XDG_CONFIG_HOME/statera/theme` on Linux, or `~/.config/statera/theme` when `XDG_CONFIG_HOME` is absent.

See [architecture](docs/STATERA_ARCHITECTURE.md), [theme design](docs/STATERA_THEMES.md), [roadmap](docs/STATERA_ROADMAP.md), and [release procedure](docs/RELEASING.md).
