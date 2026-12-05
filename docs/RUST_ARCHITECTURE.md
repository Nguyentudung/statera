# Rust-native architecture

## Current decision

Use a Cargo workspace with a dependency-free `geogebrax-core` crate for math and later a `geogebrax-app` GPUI crate. The core now contains viewport transforms, standalone expression parsing/evaluation, a separate expression binder, the construction registry/graph, first-class function values and 2D graph sampling. No GPUI revision has been selected yet.

```
GPUI input and panels -> application actions -> construction/document core
                             |                        |
                       viewport state         parser/evaluator/geometry
                             |                        |
                       render scene <--------- graph sampler
```

Core public concepts: `Viewport2D` owns reversible world/screen mapping (screen Y down), scale and origin; expression AST owns source-independent evaluation with typed errors. `binding` maps parsed scalar and function names to stable `ObjectId`s while keeping function parameters local. `Construction` owns one typed object registry and separate producer operations, validates structural edits, and recomputes affected descendants in deterministic topological order. Its model is specified in [CONSTRUCTION_MODEL.md](CONSTRUCTION_MODEL.md). The [function engine](FUNCTION_ENGINE.md) evaluates scalar-input functions, including nested calls, in that same registry. `graph` adaptively samples a function over a viewport and returns disconnected world-space paths. A renderer will consume these paths and transform coordinates; it will not evaluate expressions. GPUI will receive core state and emit actions, without appearing in core dependencies.

Keep the graph sampler separate from viewport navigation; use explicit finite/domain checks. Handle geometry degeneracy as typed results. Recompute only descendants of changed nodes, in topological order. A versioned native document format will serialize mathematical definitions, view settings and styles rather than GPU/UI objects. History should store reversible actions or snapshots, chosen after measuring document size and edit behavior.

Dependencies are added only after assessing maintenance and licenses. GPUI is the desktop framework required for the eventual shell; no JavaScript/WebView runtime is planned. Benchmark computation and rendering separately, with explicit workload and machine metadata.

## Architectural risks and decisions pending evidence

- Parser semantics: implicit multiplication and function syntax require focused GeoGebra behavior tests before compatibility claims.
- Floating point: all public coordinate and evaluation APIs reject non-finite inputs/results; tolerance policies must be operation-specific.
- Native persistence: schema and compatibility policy must be decided before save/open work; `.ggb` is ZIP/XML and should be treated as import/export work, not the native schema.
- UI dependency: pin a GPUI revision and verify OS/build support when starting the desktop shell.
