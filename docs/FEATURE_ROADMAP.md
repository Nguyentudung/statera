# Feature roadmap and acceptance gates

See [inventory](FEATURE_INVENTORY.md) for source evidence and estimated priority. Each increment must compile, pass relevant tests, and keep the core independent of GPUI.

## Phase 1: usable 2D application

1. **Foundation (current increment).** Pure Rust coordinate transform and scalar expression parser/evaluator. Acceptance: inverse transforms across positive scales; pan/zoom anchor invariance; precedence and function cases; explicit errors for syntax, unknown names, domain failures, division by zero and non-finite results; `cargo test` and `cargo clippy` pass. This is a foundation, **not yet the first usable-app milestone**.
2. **Construction and graph core (complete for the current scope).** The [construction model](CONSTRUCTION_MODEL.md) has scalar/point/function objects, ID binding, DAG validation, deterministic descendant updates and status propagation. The [function engine](FUNCTION_ENGINE.md) supports nested calls, scalar captures, redefinition and adaptive 2D sampling over viewport-derived or explicit mathematical bounds, with gaps at undefined/discontinuous regions. Tests cover `1/x`, `sqrt(x)`, `log(x)`, shifted poles, tangent asymptotes, a defined island, smooth-curve error and domain restrictions. Construction and function benchmark baselines are recorded. Numerical sampling is heuristic; its limitations are documented.
3. **Geometry core (initial slice implemented).** Free/dependent points, segments, lines, rays, circles, polygons, line/circle intersections, geometry commands, scene preparation and initial GPUI tools now share the construction DAG. Numeric and degenerate tests cover zero-length inputs and coincident/tangent cases. Next: richer hit testing, geometric constraints, segment/ray intersections, self-intersecting polygon policy and interactive verification.
4. **GPUI native shell (graphing, geometry and first Classic-style shell slice implemented).** The native window now has menu and compact grouped tool rows, Algebra and Graphics Views, optional Input Bar hidden by default, axes/grid/labels, per-object visibility, canvas stroke selection, and mouse pan/zoom. Algebra uses GPUI visible-range list rendering for independent scrolling. Geometry tools create and move points and dependent shapes. Scene preparation caches unchanged geometry and graph paths. Next: manually verify menu/dropdown/list interaction on a real desktop, then implement type grouping/sorting, context menus, real document persistence and history, properties, text editing, tool help, mathematical typesetting, and layout preferences. Record list scroll and GPU frame times before declaring the broader shell complete.
5. **Persistence and history.** Versioned native document, save/open, undo/redo. Acceptance: round-trip every Phase 1 object and setting, safe failure for malformed files, undo/redo preserves dependencies, restart smoke test. `.ggb` interoperability is a separate later task.

**First MVP milestone:** after increments 1–5, a teacher can enter and edit at least six sample functions (`x^2`, `sin(x)`, `cos(x)`, `2x+3`, `sqrt(x)`, `log(x)`), display several together, pan/zoom, construct and move core 2D geometry, undo/redo and save/reopen the project. CI passes core tests and desktop build; a human verifies interaction. Record RSS/PSS, startup time, idle CPU and p95 frame time on a named machine before declaring done.

Foundation baseline (2026-12-05, Intel Core Ultra 5 322, x86_64, Rust 1.99.1, release build, one million iterations): `sin(x)+x^2` AST evaluation about **82 ns/evaluation**; world-to-screen transform about **0.9 ns/point**. These are local microbenchmarks, not end-to-end graph or UI performance and not a cross-machine target. Re-run `cargo run --release -p geogebrax-core --example core_bench` after core changes.

## Phase 2

Add one vertical slice at a time: constraints and advanced geometry; parametric/polar/implicit plotting; calculus and numerical solvers; symbolic CAS with explicit engine/license decision; sliders/animation; 3D; statistics/spreadsheet. Each slice starts with a deep review of its GeoGebra reference implementation and documented acceptance examples.

## Phase 3

Profile real workloads before optimizing sampling, memory and startup. Then evaluate keyboard workflows, extension APIs and optional educational assistance. Do not spend Phase 1 effort on speculative infrastructure.
