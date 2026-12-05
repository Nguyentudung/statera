# Interactive 2D geometry engine

## Implementation plan

1. Extend the existing `Construction` operation definitions and `MathValue` with 2D geometry. Keep one object registry and the existing incremental topological update path.
2. Add a small UI-independent geometry module for validated line, circle, polygon and intersection calculations. Represent degenerate results as `Undefined` and reject incorrect argument types before mutation.
3. Parse geometry commands separately from scalar/function expressions, bind point names to existing object IDs, and route desktop input through the same construction.
4. Extend scene preparation and GPUI canvas interactions while preserving function graphing, zoom, pan and selection.
5. Verify geometry and dependency edge cases, scene preparation and the whole workspace; benchmark CPU construction updates and scene preparation separately from GPU painting.

This plan follows the existing `Construction` model: one producer per object, stable IDs, explicit dependencies, and recomputation of affected descendants only. The existing function sampler remains independent of geometry and GPUI.

## Implemented model and commands

`geometry.rs` owns finite Euclidean values and numeric algorithms. `Construction` stores free and expression-dependent points, lines, segments, rays, circles, polygons, and intersection sets as `MathValue` variants. A line has an origin and unit direction; a segment stores both endpoints; a ray stores its origin and forward unit direction. A circle stores center and positive radius. A polygon stores ordered vertices plus perimeter and unsigned shoelace area. `Intersections2(Vec<Point2>)` represents zero, one or two finite intersections; coincident lines/circles yield `Undefined(InfiniteIntersections)`.

The registry APIs `add_two_point_geometry`, `add_circle_radius`, `add_circle_points`, `add_polygon`, and `add_intersections` validate input types and insert operations with point/scalar dependencies. `set_point` updates only affected descendants in topological order; `is_free_point` identifies draggable sources. Invalid command arguments reject before mutation. Degenerate values remain registered but explicitly `Undefined`. `delete` rejects an object with dependents; `delete_cascade` removes its descendant closure.

`commands::parse` handles command syntax without evaluating geometry. `commands::execute` resolves names in the same construction registry. Supported input includes `A = Point(1, 2)`, `B = Point(a+1, 2)`, `s = Segment(A, B)`, `l = Line(A, B)`, `r = Ray(A, B)`, `c = Circle(A, 2)`, `c = Circle(A, B)`, `c = Circle(A, B, C)`, `p = Polygon(A, B, C)`, and `i = Intersect(l, c)`. Function syntax continues through the existing function parser. Numeric `Point` arguments create free draggable points; expression coordinates create dependent points.

The desktop scene preparation clips lines, segments, rays and polygon edges to the viewport, samples circles to a pixel-based resolution, and emits markers for points/intersections. The paint pass creates GPUI paths. Polygon fills are translucent. Selection changes color/width. The scene is cached by construction revision, camera, size and selection, so an unchanged repaint reuses its screen-space geometry and grid. The Graphics View has Move, Point, Segment, Line, Circle and Polygon tools. Clicking empty space with a construction tool creates a free point; two vertices complete a segment/line/circle. Clicking the first vertex again closes a polygon of at least three vertices. Dragging a free point updates dependents. Algebra entries and canvas points can be selected, with deletion delegated to the construction.

## Validation and limits

Core tests cover command binding, stable dependencies, affected-only updates, deletion, degenerate recovery, areas/perimeters, and representative intersections. Desktop tests cover input coexistence, geometry scene preparation and selection. The release benchmark creates 500 dependent lines in about 1.025 ms and moves their source point with 500 unrelated lines in about 0.272 ms/update over 100 updates. A cold CPU scene preparation of 500 segments averaged 0.061 ms over 100 preparations. These numbers were measured locally on an Intel Core Ultra 5 322, x86_64 Linux, Rust 1.99.1; they do not measure GPU frame time or interactive latency. Reproduce with `cargo run --release -p geogebrax-core --example geometry_bench` and `cargo test --release -p geogebrax-desktop geometry_scene_preparation_benchmark -- --ignored --nocapture`.

The initial intersection API covers infinite lines and circles, not segment/ray clipping. Polygon area uses the shoelace formula and does not validate self-intersection. Geometry hit testing targets points directly and uses cached drawn strokes to select lines, segments, rays, circles and polygon outlines. The toolbar now uses compact tool icons; Line and Segment share a dropdown. UI event behavior still needs a manual desktop check. No GPU frame-time benchmark has been run. Document serialization, undo/redo, angle/distance measurements, and native text input remain later work.
