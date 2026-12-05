# Rust-native architecture

## Current decision

Use a Cargo workspace with a dependency-free `geogebrax-core` crate for math and a `geogebrax-desktop` GPUI binary for the native shell. The core contains viewport transforms, standalone expression parsing/evaluation, a separate expression binder, the construction registry/graph, first-class function values, 2D graph sampling and [2D geometry](GEOMETRY_ENGINE.md). GPUI `0.2.2` is pinned at the workspace root; the desktop data flow is documented in [GPUI_ARCHITECTURE.md](GPUI_ARCHITECTURE.md).

```
GPUI input and panels -> application actions -> construction/document core
                             |                        |
                       viewport state         parser/evaluator/geometry
                             |                        |
                       render scene <--------- graph sampler
```

Core public concepts: `Viewport2D` owns reversible world/screen mapping (screen Y down), scale and origin; expression AST owns source-independent evaluation with typed errors. `binding` maps parsed scalar and function names to stable `ObjectId`s while keeping function parameters local. `Construction` owns one typed object registry and separate producer operations, validates structural edits, and recomputes affected descendants in deterministic topological order. Its model is specified in [CONSTRUCTION_MODEL.md](CONSTRUCTION_MODEL.md). The [function engine](FUNCTION_ENGINE.md) evaluates scalar-input functions, including nested calls, in that same registry. `graph` adaptively samples a function over either a `Viewport2D` or explicit world-coordinate `GraphBounds` and returns disconnected world-space paths. The desktop `Camera` maps these mathematical coordinates to screen coordinates. GPUI receives core state and emits actions, without appearing in core dependencies. `Construction::expression_source` and `function_parameter` allow the Algebra View to display registered definitions without duplicating the registry.

Desktop wheel and button zoom share the same camera operation. The GPUI shell uses the native OS title bar, a compact menu/tool row, and keeps zoom controls in the Graphics View. View-only visibility, axes, grid and selection state live in `DesktopState`; the construction registry remains the mathematical source of truth. A separate appearance revision invalidates cached scenes when only view state changes. The Algebra View's `uniform_list` renders its visible rows from stable object IDs without cloning the construction.

Keep the graph sampler separate from viewport navigation; use explicit finite/domain checks. Handle geometry degeneracy as typed results. Recompute only descendants of changed nodes, in topological order. A versioned native document format will serialize mathematical definitions, view settings and styles rather than GPU/UI objects. History should store reversible actions or snapshots, chosen after measuring document size and edit behavior.

Dependencies are added only after assessing maintenance and licenses. GPUI is the desktop framework required for the eventual shell; no JavaScript/WebView runtime is planned. Benchmark computation and rendering separately, with explicit workload and machine metadata.

## Architectural risks and decisions pending evidence

- Parser semantics: implicit multiplication and function syntax require focused GeoGebra behavior tests before compatibility claims.
- Floating point: all public coordinate and evaluation APIs reject non-finite inputs/results; tolerance policies must be operation-specific.
- Native persistence: schema and compatibility policy must be decided before save/open work; `.ggb` is ZIP/XML and should be treated as import/export work, not the native schema.
- UI performance: GPUI canvas prepaint samples functions synchronously when the construction, camera, selection or size changes. An unchanged repaint reuses the cached scene; measure real frame time before adding background work.
