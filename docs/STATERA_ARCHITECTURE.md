# Statera architecture

## Workspace

The Cargo workspace contains `statera-core` and `statera-desktop`, both at version 0.0.2. `statera-core` has no GPUI dependency. The desktop application uses GPUI 0.2.2 and embeds a small set of Lucide icons for window controls. The native window opens the Distribution Lab by default. The root manifest owns shared versions and metadata.

## Computational core

- `distributions`: validated Normal, Uniform, Binomial, and Poisson models. Continuous PDF and discrete PMF are separate operations; CDF, inclusive discrete interval probability, moments, plot samples, and seeded sampling are common APIs. Errors distinguish invalid parameters, ranges, non-finite inputs, wrong measure, and overflow.
- `probability`: Bayes posterior and total probability for a two-branch event model, with explicit undefined-condition handling.
- `statistics`: finite-data summary with Welford variance, median, extrema, and equal-width histogram bins. Sample variance is absent for a single observation.
- `simulation`: seeded running-mean experiments. UI drawing and screen coordinates are outside this module.

`statrs 0.19.1` handles distribution functions. `rand 0.10.4` and `rand_distr 0.6.0` handle seeded random sampling. `StdRng` provides reproducibility within a fixed build/dependency set; exact cross-version bitstream compatibility is not promised. `ndarray`, `polars`, and direct `wgpu` integration are deferred until real features require them.

## UI state and rendering

`statera-desktop/src/statera.rs` owns the selected workspace, current distribution, sampled data, histogram, simulation series, and probability inputs. The sidebar switches among Overview, Probability, Distribution Lab, Statistical Analysis, and Simulation Lab. Statistical Inference is labeled planned and cannot be opened. Parameter changes validate a candidate model before committing it and refreshing derived data. The distribution and simulation chart painters consume numerical outputs from the core, then transform coordinates to pixels. Theme selection is a GPUI global preference; all windows refresh when it changes. See [theme details](STATERA_THEMES.md).

The UI currently samples 1,000 observations synchronously per action and caps simulation controls at 10,000 draws. This is suitable for the current small workbench but is not a background job system. Larger simulations will need cancellable workers and result revision tracking.

## Migration decisions

| Disposition | Components | Reason |
| --- | --- | --- |
| Removed | Geometric object registry, dependency graph, expression parser, construction commands, coordinate canvas, tool icons, associated tests and documentation | These served the discontinued geometry workflow and would complicate statistical data models. |
| Retained | GPUI lifecycle, window controls, centralized theme, generic Lucide controls, CI and packaging structure | These remain useful for a native scientific workbench. |
| Rebuilt | Core numerical crate, workspace navigation, chart views, parameter panel, application metadata and release names | Statistical models, datasets and experiments now define the user workflow. |

The old source files are deleted from the working tree. Their historical Git records remain available until repository history is explicitly rewritten; this migration does not rewrite history or change the configured remote.

## Limitations

There is no dataset import or editing yet. Distribution parameters use bounded step controls rather than arbitrary text input. Quantiles, inference, and advanced simulation designs are future work. Cross-platform release packages have been renamed in source but require actual CI runs before support can be claimed.
