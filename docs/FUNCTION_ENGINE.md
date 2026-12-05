# Function engine and 2D sampling

Implemented in `geogebrax-core` on 2026-12-05. No GPUI or third-party dependency is involved.

## API and data flow

[`Construction::add_function(label, parameter, source)`](../crates/geogebrax-core/src/construction.rs) creates a `MathType::Function1` object in the existing registry. `define_function("f(x) = 2*x+3")` accepts a complete definition and redefines an existing function of that name in place. `redefine_function(id, parameter, source)` retains the same object ID and rewires dependency edges atomically. `evaluate_function(id, x)` evaluates at one finite real input. `expression_source(id)`, `dependencies(id)`, `get(id)` and `by_label(label)` inspect the function through the same APIs used for scalars and points. Standard `rename`, `delete` and `delete_cascade` rules apply.

The parser recognizes named calls, including nested calls. The binder distinguishes built-ins (`sin`, `cos`, `tan`, `sqrt`, `abs`, `ln`, `log`, `exp`), lexical parameters and references to scalar/function object IDs. A function definition such as `g(t)=f(t)+a` adds graph edges from both `f` and `a` to `g`. Existing scalar and point-coordinate expressions can call functions. When `a` or `f` changes, the construction's topological update marks `g` and its descendants; unrelated objects stay untouched. Function values contain the bound expression and parameter; they are not sampled during construction recomputation.

`evaluate_function` returns a finite `f64` or a typed `expression::Error`. Domain failures, division by zero and non-finite results are explicit. A function can be valid even when it is undefined at individual `x` values. Invalid source syntax makes the function object `Invalid`; an invalid captured input makes the function object `Undefined` and propagates to dependents. References survive renaming because the bound expression stores IDs. A rejected redefinition leaves the prior definition and values intact.

[`graph::sample_function`](../crates/geogebrax-core/src/graph.rs) takes a construction, function ID, `Viewport2D` and `SamplingConfig`. `sample_function_in_bounds` accepts explicit `GraphBounds { x_min, x_max, y_min, y_max }`, with independent X and Y scales for the configured screen dimensions. Both return `SampledCurve { segments, evaluations, truncated }`, where each `CurveSegment` holds world-coordinate points ready for a renderer to transform. The sampler does not issue drawing commands. It samples the visible X range, optionally intersects it with an inclusive domain restriction, and adaptively subdivides intervals based on midpoint deviation measured in pixels. Undefined probes break paths; intervals that remain unresolved at maximum depth are left unconnected. When an interval's endpoints and midpoint are all undefined, quarter probes can find a narrow defined region before the interval is skipped. The evaluation budget bounds work and reports truncation.

Default sampling settings: 800×600 px, 6 px initial step, 0.75 px midpoint tolerance, depth 14, and 100,000 evaluations. Callers should set viewport size, tolerances and budget for their workload. A missing, wrong-type or non-valid function returns `SampleError`; per-X undefined values create gaps rather than failing the entire plot.

## Verification and limits

Integration tests cover chained calls, scalar captures, label rename, redefinition, cycle rollback, deletion, invalid/undefined recovery, point-coordinate calls, smooth-curve accuracy, adaptive density, explicit mathematical bounds, domain restrictions, reciprocal and tangent asymptotes, a shifted pole, a defined island amid undefined samples, budget exhaustion and changed samples after scalar edits. Existing construction and foundation tests remain in the workspace suite. The scalar parser accepts `2e` as implicit multiplication while preserving scientific notation such as `2e3`.

Sampling is a finite numerical probe, so it cannot prove continuity. Narrow valid islands can still be missed if all five initial probes are undefined. Oscillations above the chosen initial sampling rate may alias. Near-pole or removable discontinuities can require finer configuration; the current algorithm leaves unresolved intervals as gaps to avoid drawing a false connection. There is no interval arithmetic, symbolic limit analysis, parametric/polar curve support, implicit plotting, GPU path generation or automatic viewport clipping of Y values yet. A named expression followed by parentheses is parsed as a call; implicit multiplication remains available as `2x` and `2(x+1)`, but `a(x)` is a function call, so write `a*(x)` for scalar multiplication.

## Release benchmark baseline

Command: `cargo run --release -p geogebrax-core --example function_bench`. Repeated on Intel Core Ultra 5 322, x86_64, Rust 1.99.1, 2026-12-05 after bounds and quarter-probe changes. Evaluation cases used 1,000 warmup calls and 500,000 timed calls each; sampling cases used one warmup and 200 timed samples each. The viewport was 800×600 px at 80 px/world unit. Results are local wall-clock baselines, not service-level targets:

| Workload | Result |
| --- | ---: |
| `2*x+3` evaluation | 21.7 ns/evaluation |
| `simple(x)+sin(x)` nested evaluation | 56.3 ns/evaluation |
| `2*x+3` sampling | 6.7 µs/sample; 269 evaluations, 1 segment |
| `sin(8*x^2)+cos(3*x)` sampling | 288.3 µs/sample; 3,125 evaluations, 1 segment |
| `1/x` sampling | 43.2 µs/sample; 2,937 evaluations, 2 segments |
| `tan(x)` sampling | 259.3 µs/sample; 10,917 evaluations, 5 segments |
