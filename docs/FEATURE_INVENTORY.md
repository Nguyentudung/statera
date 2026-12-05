# Feature inventory and priority

Evidence is the [GeoGebra source survey](GEOGEBRA_ARCHITECTURE.md). Priority is a product estimate for typical classroom use, **not measured usage**. `P0` is required for a useful 2D release; `P1` follows; `P2` is later. A source location indicates capability present in GeoGebra, not implementation in GeoGebraX.

| Feature family | Examples | GeoGebra source evidence | Priority / phase |
| --- | --- | --- | --- |
| Coordinates and navigation | axes, grid, labels, zoom, pan, visibility | `euclidian/EuclidianView`, `EuclidianController`, settings | P0 / 1 |
| Algebra input | precedence, variables, functions, errors, implicit multiplication | `kernel/parser/Parser.jj`, `AlgebraProcessor`, `arithmetic/ExpressionNode` | P0 / 1 |
| Function graphing | multiple functions, colors, domains, undefined gaps | `kernel/geos/GeoFunction`, `euclidian/draw/DrawParametricCurve`, `euclidian/plot/{CurvePlotter,interval}` | P0 / 1 |
| Basic geometry | points, segments, lines, rays, circles, polygons, drag, distance, angle, intersections | `kernel/geos`, `kernel/algos/AlgoCircleTwoPoints`, `AlgoIntersectLines`, `euclidian/draw` | P0 / 1 |
| App workflow | algebra/graphics panels, toolbar, properties, shortcuts, themes | desktop `AppD`, desktop GUI, common properties/settings | P0 / 1 |
| Persistence and history | save/open `.ggb` reference format; native file format, undo/redo | `io/MyXMLio`, JRE `MyXMLioJre`, `main/undo` | P0 / 1; `.ggb` import later |
| Advanced geometry | tangents, bisectors, conics, transformations, locus | `kernel/algos`, `kernel/geos/GeoConic` | P1 / 2 |
| Advanced plots | implicit, inequalities, polar, parametric, piecewise | `euclidian/plot/implicit`, `DrawParametricCurve`, `kernel/interval` | P1 / 2 |
| Calculus and numeric analysis | derivative, integral, roots, optimization | `kernel/cas/AlgoDerivative`, `AlgoIntegral`, function/optimization commands | P1 / 2 |
| Symbolic CAS | simplify, factor, solve, limits | `cas/CASparser`, `cas/giac/CASgiac`, `kernel/cas` | P1 / 2 |
| Dynamic education | sliders, animations, construction protocol | `kernel/geos/GeoNumeric`, Euclidian animation, `gui/view/consprotocol` | P1 / 2 |
| 3D | coordinates, objects, surfaces, camera | `geogebra3D/kernel3D`, `geogebra3D/euclidian3D` | P1 / 2 |
| Statistics, probability, spreadsheet | data analysis, distributions, cells | command categories in `CommandDispatcher`; `gui/view/spreadsheet`, statistics packages | P2 / 2 |
| Export and ancillary tools | images, formula rendering, keyboard, XR | `export`, `renderer-base`, `keyboard-base`, `xr-base` | P2 / 2 |
| GeoGebraX improvements | native performance, keyboard flow, plugin model | independent design proposals | P2 / 3 |

**Checklist:** `[x]` source family found; `[ ]` detailed behavior reviewed for implementation. All families above are `[x]` for classification and `[ ]` for exhaustive behavioral review. Each implementation issue must identify its exact reference files and change that row to reviewed before coding it.

**GeoGebraX implementation status (2026-12-05):** coordinate transforms, algebra, function sampling and the [initial geometry engine](GEOMETRY_ENGINE.md) are implemented in the core. The GPUI shell displays functions and initial 2D geometry, accepts geometry commands, offers grouped point/line/segment/circle/polygon tools, and supports dragging free points. A compact menu offers working actions, the Input Bar is hidden by default, and the Algebra View has per-object visibility and visible-range rendering via GPUI `uniform_list`. Canvas stroke selection and Algebra selection share stable IDs. Type grouping, context menus, robust text editing, virtual keyboard, mathematical typesetting/LaTeX persistence, properties, document workflow and history remain pending; the source-priority table above is not a completion claim.
