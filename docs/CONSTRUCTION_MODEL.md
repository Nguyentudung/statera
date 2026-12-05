# Construction object model and dependency graph

Status: scalar/point/function registry, binding and incremental dependency propagation implemented in `geogebrax-core`. The [function engine and sampler](FUNCTION_ENGINE.md) are now implemented. This document retains the broader design and marks later features below. The crate remains independent of GPUI.

## Implemented API (2026-12-05)

[`Construction`](../crates/geogebrax-core/src/construction.rs) owns the sole mathematical registry. `add_scalar`, `add_point`, `add_scalar_expr`, `add_point_from_expr` and `add_midpoint` create objects. `get`, `by_label`, `objects`, `dependencies`, `expression_source`, `evaluation_count` and `last_evaluation_order` inspect them. `set_scalar`, `set_scalars`, `set_point`, `replace_scalar_expr`, `rename`, `delete` and `delete_cascade` edit the construction. Labels are unique ASCII identifiers, excluding built-in names; IDs are monotonic and never reused. `delete` rejects objects with dependents; `delete_cascade` explicitly removes the descendant closure.

Scalar expression syntax errors create an `Invalid` object that can later be corrected. Unknown names and wrong types reject the edit. Defined expressions refer to bound object IDs even after label rename. Free scalar edits can be batched with `set_scalars`; the complete batch is validated first and shared descendants execute once. `ObjectStatus` distinguishes valid, undefined and invalid results. Runtime division by zero, domain and non-finite results become `Undefined`; an invalid upstream object makes its dependents undefined. [Binding](../crates/geogebrax-core/src/binding.rs) supports local function parameters separately from captured `ObjectId`s.

The current implementation uses one output per operation, though operations and objects are stored separately and operations have an output list. Actual multi-output operations, line/vector/circle/polygon values, edit batches mixing object types, persistence and GPUI remain future work. `MathType` reserves names for future kinds; scalar, 2D point and one-argument function values can currently be constructed. The source string for an expression is retained for editing, while the bound ID graph is authoritative; future serialization must preserve these IDs or regenerate bindings safely. The parser now treats `f(x)` as a function call, bound to a function object ID.

## Current core review

Before this milestone the core had only [`expression.rs`](../crates/geogebrax-core/src/expression.rs) and [`viewport.rs`](../crates/geogebrax-core/src/viewport.rs). The parser supports scalar arithmetic, unary signs, powers, a small set of functions, constants, and implicit multiplication such as `2x`. The original `Expr::evaluate` API still takes a `HashMap<String, f64>` for standalone use. The viewport supports world/screen conversion, pan and anchored zoom.

The separate binder resolves scalar and function references to IDs and keeps lexical function parameters distinct. The public AST and `Point2` can be constructed directly with non-finite values; construction APIs validate point sources and bound evaluation rejects non-finite scalar values. Standalone expression evaluation reports `UnknownFunction` for unknown calls. Sampling limits are recorded in [FUNCTION_ENGINE.md](FUNCTION_ENGINE.md).

GeoGebra's [`AlgoElement`](https://github.com/geogebra/geogebra/blob/58065d34/source/shared/common/src/main/java/org/geogebra/common/kernel/algos/AlgoElement.java) declares inputs and outputs; [`GeoElement.updateCascade`](https://github.com/geogebra/geogebra/blob/58065d34/source/shared/common/src/main/java/org/geogebra/common/kernel/geos/GeoElement.java) propagates changes through dependent algorithms. [`AlgorithmSet`](https://github.com/geogebra/geogebra/blob/58065d34/source/shared/common/src/main/java/org/geogebra/common/kernel/algos/AlgorithmSet.java) orders updates by construction position. The Rust proposal retains the mathematical dependency idea, with explicit typed IDs, validation and transactional graph edits. It does not translate those Java classes.

## One object system

Every user-visible mathematical entity is an `ObjectRecord` in one `Construction`, regardless of whether it is displayed in algebra, a 2D viewport, or eventually CAS/3D. UI selection, labels, style, visibility, serialization and history refer to the same `ObjectId`. A view decides whether/how it can render an object's value; it does not own a second mathematical copy.

| Concept | Proposed contents and invariant |
| --- | --- |
| `ObjectId(u64)` | Stable within a document; monotonically allocated and never reused, so deleted references cannot silently target a new object. Persisted IDs are remapped on document merge. |
| `OperationId(u64)` | Identifies a producer. Exactly one producer owns each object output. An operation may produce several objects, such as both line/circle intersections. |
| `ObjectRecord` | ID, optional unique label, declared `MathType`, producer ID and output slot, computed `ObjectStatus`, revision. Appearance data is attached by ID outside the math record. |
| `OperationRecord` | Typed definition, deduplicated input object IDs, ordered output IDs/types, revision. Free objects are source operations with no inputs. |
| `MathValue` | Currently scalar, 2D point and function of one real variable; later vector/line/circle/polygon, 3D and symbolic variants. No untyped `Any` or UI objects in the core. |
| `ObjectStatus` | `Valid(MathValue)`, `Undefined(UndefinedReason)`, or `Invalid(InvalidReason)`. No NaN/infinity is stored as a valid geometric or scalar value. |

`MathType` is an explicit type descriptor independent of rendering: `Scalar`, `Point2`, `Vector2`, `Line2`, `Circle2`, `Polygon2`, `Function1`, with future `Point3`, `Plane3`, `Surface`, `Symbolic` variants. Geometry types can carry specific representations internally (for example a normalized implicit line and an ordered polygon vertex list), while the public type remains stable. Segments and rays should be additional typed 2D values when their operations are introduced; they must not be conflated with an infinite line. A function value holds a bound expression with a *local* argument and immutable captured values/references; it is not sampled at construction update time. Plotting evaluates it over a viewport separately.

`Definition` is distinct from `MathValue`: a free point's definition is its editable coordinates; a midpoint's definition names two point inputs; a function definition contains a parsed/bound expression; an intersection operation can declare two output slots. Definitions are the source of truth for save/open and undo. Computed values are disposable caches. Use explicit operation variants for supported mathematics. Add new variants and type rules as features arrive, rather than a speculative plugin/trait-object evaluator. CAS results and 3D objects then enter this same registry and graph.

### Example

```text
source a: Scalar(2) ─────────┐
                             ├─ function f(x)=a*x ── Function1
source A: Point2(0,0) ────────┐
source B: Point2(4,0) ────────┴─ midpoint(A,B) ───── Point2 M
source C: Point2(0,3) ─────────── line(A,C) ──────── Line2 l
                                              M,l ── further construction
```

Changing `a` recomputes `f` and its object dependents, but does not touch the geometry branch. Moving `A` recomputes midpoint and line outputs, then their descendants. Graph pixels are regenerated from the revised function snapshot; they are not construction objects.

## Binding and graph invariants

Parsing produces a syntax tree. A separate binder resolves global labels to `ObjectId`s, validates their types, and treats function parameters such as `x` as lexical locals. It extracts the direct dependency IDs from the bound definition. This makes label rename independent of mathematical identity and prevents changing a name from silently changing references. No evaluation consults the UI label table. Built-ins and constants are resolved distinctly from user objects. Ambiguous syntax such as implicit multiplication versus a user function call must have explicit parser tests before enabling user functions.

The graph is bipartite: `ObjectId -> OperationId` for each input, and `OperationId -> ObjectId` for each output. Maintain both producer/input links and reverse `consumers[ObjectId]` adjacency. A free source operation has no incoming edge. Every output has one producer. Multi-output operations compute their output tuple once per update; each output has its own status and stable ID. No operation may depend on one of its own outputs. Replacing a definition or binding can change graph edges, so cycle checks cover edits as well as creation.

Construction edits are transactions: stage records/edges/label changes, verify referenced IDs, output arity/types, uniqueness and acyclicity, then commit atomically. Detect cycles with a topological sort (or bounded DFS on the proposed edges); return the cycle path as an edit error. A rejected edit leaves records, caches, revisions and labels unchanged. Structural failures such as missing IDs, wrong input type and cycles reject the transaction. An entered expression with invalid syntax may be retained as an `Invalid` object definition to support algebra-panel feedback; it has no newly bound dependencies until corrected, and its existing dependents become undefined. This is a deliberate edit policy, to be tested separately from transactional structural validation. Deletion with consumers is rejected by default; an explicit cascade-delete action can remove the descendant closure.

## Incremental update propagation

1. Collect all changed source/definition operations in one edit batch. Update the graph only after structural validation.
2. Walk reverse adjacency to collect the affected descendant operation set. Unrelated operations stay untouched. Include operations whose definition changed even if their input values did not.
3. Topologically order only that affected set (deterministic `OperationId` tie-break). Each operation executes at most once per batch, even in a diamond or after several input edits. Evaluate inputs from already-updated object statuses.
4. Publish all new output statuses and revisions as one construction change set. Subscribers (algebra panel, graphics scene, sampler) receive changed IDs and the construction revision. They do not trigger mathematical recomputation themselves.

Initial implementation recomputes the affected closure even when an intermediate result happens to equal its old value. That is already incremental by graph region and avoids fragile floating-point equality decisions. Later, per-output change pruning may use exact structural equality or operation-specific semantics; it must never use arbitrary epsilon equality to suppress required updates. Graph edits are expected to cost at most `O(V_affected + E_affected)` for propagation plus affected topological sorting, with full-graph validation allowed for rare structural edits. A source drag should not topologically sort the entire document every frame.

The construction remains a single writer. Current sampling borrows it immutably. Future background workers should receive immutable snapshots tagged with revision and discard stale results. The graph itself does not require background threads in the MVP. UI styles/visibility can change without recomputing mathematical values; visibility changes only invalidate drawing.

## Undefined, invalid and numerical behavior

An operation with an undefined/invalid required input yields `Undefined(Upstream { object_id })` at its outputs; retain the originating cause for diagnostics. A valid operation may itself yield `Undefined` for a domain error, degenerate construction, non-finite computation or an absent intersection. Multiple results can have different statuses (for example one tangent intersection exists, a second slot is undefined). An `Invalid` status means a definition cannot currently be parsed or bound; it remains visible/editable, and dependents are undefined. Do not put `Option<f64>` or NaN into otherwise defined objects as an implicit invalid state.

Numerical tolerance is operation-specific. In particular, near-parallel lines, coincident objects, tangent intersections and nearly zero vector norms require documented policies and tests. Function evaluation can be undefined at particular input `x` values while the function object remains defined; the sampler must split paths at undefined points and suspected discontinuities. This distinction prevents one bad sample from invalidating the whole function object.

## Implementation slices and test strategy

1. **Done:** stable IDs, labels, free scalar/point values, scalar/coordinate expressions, midpoint, statuses and immutable reads. Tests cover non-reuse, duplicate labels, non-finite rejection and atomic numeric edits.
2. **Done for scalar binding:** references to IDs and reserved locals, reverse edges, typed inputs, cycles and transactional replacement. Tests cover rename stability, wrong types, self/indirect cycles, rollback and deletion policy.
3. **Done for current operations:** deterministic descendant propagation, diamond and multi-source batch updates, unrelated branch exclusion, invalid/undefined propagation and recovery, plus scalar/function captures. Multi-output operations remain to be implemented.
4. **Done for explicit functions:** function objects and adaptive graph sampling, including sample-local domain failures. **Next:** vectors/lines/circles/polygons and intersections; test numerical degeneracy and later snapshot freshness.

The release microbenchmark in [`construction_bench.rs`](../crates/geogebrax-core/examples/construction_bench.rs) updates a 500-node chain beside 500 unrelated nodes. On an Intel Core Ultra 5 322 with Rust 1.99.1, 100 updates averaged about **0.310 ms/update**; the unrelated branch's evaluation counts remained unchanged. This is a local baseline, not a performance target.

Use independent mathematical reference cases and property tests where valuable: midpoint symmetry, translation invariance, line incidence, coordinate round trips and graph DAG invariants. For graph tests, count operation evaluations rather than inferring increments from elapsed time. Benchmark a long chain, a wide fan-out and a large unrelated branch, recording graph size, affected count, wall time and allocations. Run `cargo test --workspace`, Clippy and `cargo fmt --check` at each slice. Compare selected behavior with GeoGebra tests/source before claiming compatibility; the current source survey is not a full behavioral specification.
