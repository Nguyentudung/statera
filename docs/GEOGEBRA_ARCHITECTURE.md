# GeoGebra source architecture: investigation log

Reference: [`geogebra/geogebra`](https://github.com/geogebra/geogebra/tree/58065d34c06115adfafac84a93390f6e39c36799), commit `58065d34` (shallow checkout inspected 2026-12-05). This is a structured subsystem survey of a 10,481-file checkout, **not** a line-by-line review of every file. Paths below refer to that commit.

## Repository map and entry points

| Area | Observed role | Evidence |
| --- | --- | --- |
| `source/shared/common` | Cross-platform kernel, geometry, parser grammar, algebra, Euclidian views, commands, CAS interfaces, 3D, serialization model | [`Kernel.java`](https://github.com/geogebra/geogebra/blob/58065d34/source/shared/common/src/main/java/org/geogebra/common/kernel/Kernel.java), [`Construction.java`](https://github.com/geogebra/geogebra/blob/58065d34/source/shared/common/src/main/java/org/geogebra/common/kernel/Construction.java) |
| `source/shared/common-jre` | JRE implementations and the largest test suite; ZIP/XML IO | [`MyXMLioJre.java`](https://github.com/geogebra/geogebra/blob/58065d34/source/shared/common-jre/src/main/java/org/geogebra/common/jre/io/MyXMLioJre.java) |
| `source/desktop` | Swing/AWT desktop shell, desktop renderer and canvas, JOGL bridge | [`GeoGebra.java`](https://github.com/geogebra/geogebra/blob/58065d34/source/desktop/desktop/src/main/java/org/geogebra/desktop/GeoGebra.java), [`AppD.java`](https://github.com/geogebra/geogebra/blob/58065d34/source/desktop/desktop/src/main/java/org/geogebra/desktop/main/AppD.java) |
| `source/web` | GWT web application, web canvas/renderer/keyboard and Cypress UI tests | [`Web.java`](https://github.com/geogebra/geogebra/blob/58065d34/source/web/web/src/main/java/org/geogebra/web/full/Web.java) |
| `source/shared/editor-base`, `renderer-base`, `keyboard-base`, `canvas-base`, `xr-base`, `giac-jni` | Shared editing, formula display, keyboard, drawing abstractions, XR, CAS bridge | module directory and Gradle files |
| `source/build-logic`, `source/openrewrite` | Build conventions and source maintenance | Gradle files |

The repository README gives `./gradlew -p source/desktop :desktop:run` and `./gradlew -p source/web :web:run` as launch routes. Desktop `GeoGebra.main` and web `Web.onModuleLoad` are concrete entry points. `GeoGebra3D` and `Web3D` provide 3D variants.

Within `shared/common`, the first-level package survey found `cas`, `euclidian`, `geogebra3D`, `gui`, `io`, `kernel`, `main`, `plugin`, `properties`, `spreadsheet`, `scientific`, `export`, `exam`, `keyboard`, and other support packages. Within `kernel`, the major families include `algos`, `arithmetic`, `commands`, `geos`, `parser`, `cas`, `statistics`, `interval`, `implicit`, `integration`, `roots`, `prover`, `matrix`, `discrete`, `optimization` and `scripting`. This classifies the full major-package tree without implying detailed inspection of every implementation.

## Mathematical flow

Text input reaches [`AlgebraProcessor`](https://github.com/geogebra/geogebra/blob/58065d34/source/shared/common/src/main/java/org/geogebra/common/kernel/commands/AlgebraProcessor.java), which calls `parser.parseGeoGebraExpression` and dispatches a `ValidExpression`. The grammar is [`Parser.jj`](https://github.com/geogebra/geogebra/blob/58065d34/source/shared/common/src/main/javacc/org/geogebra/common/kernel/parser/Parser.jj); [`GParser`](https://github.com/geogebra/geogebra/blob/58065d34/source/shared/common/src/main/java/org/geogebra/common/kernel/parser/GParser.java) extends the generated parser with application-specific errors. [`ExpressionNode`](https://github.com/geogebra/geogebra/blob/58065d34/source/shared/common/src/main/java/org/geogebra/common/kernel/arithmetic/ExpressionNode.java) delegates evaluation to the kernel evaluator. Function names are handled in `kernel/parser/function`.

[`Construction`](https://github.com/geogebra/geogebra/blob/58065d34/source/shared/common/src/main/java/org/geogebra/common/kernel/Construction.java) maintains an ordered construction list and algorithm list. [`GeoElement`](https://github.com/geogebra/geogebra/blob/58065d34/source/shared/common/src/main/java/org/geogebra/common/kernel/geos/GeoElement.java) represents mathematical objects; [`AlgoElement`](https://github.com/geogebra/geogebra/blob/58065d34/source/shared/common/src/main/java/org/geogebra/common/kernel/algos/AlgoElement.java) declares inputs/outputs and computes dependent objects. `GeoElement.updateCascade` updates the changed object and its dependent algorithm set. `Construction.updateConstruction` is a broader recomputation path. This distinction motivates incremental dependency updates in Rust.

[`CommandDispatcher`](https://github.com/geogebra/geogebra/blob/58065d34/source/shared/common/src/main/java/org/geogebra/common/kernel/commands/CommandDispatcher.java) routes named commands through factories for geometry, algebra, functions, conics, statistics, CAS, 3D and other groups. The `commands` package contains more than 100 `Cmd*` source files. Representative geometry algorithm: [`AlgoIntersectLines`](https://github.com/geogebra/geogebra/blob/58065d34/source/shared/common/src/main/java/org/geogebra/common/kernel/algos/AlgoIntersectLines.java) binds two lines as input and a point as output.

## Display, files, history, tests

[`EuclidianView`](https://github.com/geogebra/geogebra/blob/58065d34/source/shared/common/src/main/java/org/geogebra/common/euclidian/EuclidianView.java) owns 2D view coordinates, drawing and view updates. [`EuclidianController`](https://github.com/geogebra/geogebra/blob/58065d34/source/shared/common/src/main/java/org/geogebra/common/euclidian/EuclidianController.java) handles interaction. `draw/DrawPoint`, `DrawLine`, `DrawConic` and `DrawParametricCurve` specialize rendering. [`CurvePlotter`](https://github.com/geogebra/geogebra/blob/58065d34/source/shared/common/src/main/java/org/geogebra/common/euclidian/plot/CurvePlotter.java) samples curves with a minimum of 80 points and a width-based density; `CurveSegmentPlotter` subdivides segments. `plot/interval` and `plot/implicit` address discontinuities and implicit plots separately.

[`MyXMLio`](https://github.com/geogebra/geogebra/blob/58065d34/source/shared/common/src/main/java/org/geogebra/common/io/MyXMLio.java) names `geogebra.xml`; [`MyXMLioJre`](https://github.com/geogebra/geogebra/blob/58065d34/source/shared/common-jre/src/main/java/org/geogebra/common/jre/io/MyXMLioJre.java) reads/writes ZIP entries for `.ggb`, including XML, defaults, macros, thumbnail and images. [`DefaultUndoManager`](https://github.com/geogebra/geogebra/blob/58065d34/source/shared/common/src/main/java/org/geogebra/common/main/undo/DefaultUndoManager.java) stores XML construction states and reloads them for undo; other action based undo classes also exist.

`source/shared/common-jre/src/test` contains roughly 789 files in the survey, including parser, construction, geometry, CAS, plot interval and XML tests. Desktop and web have additional tests. These are useful behavioral references, not evidence that every feature works in GeoGebraX.

## Survey status

- [x] Top-level and module tree classified; desktop/web entry points located.
- [x] Parser, evaluation, commands, construction, dependency and representative geometry algorithms located and sampled.
- [x] 2D rendering, sampling, file format, history and major test directories sampled.
- [x] 3D kernel/view, CAS/Giac, statistics, spreadsheet, keyboard/editor and web UI directories classified by source paths; 3D kernel/view and CAS entry classes sampled.
- [ ] Deep algorithm review for each command, CAS operation, 3D primitive, statistics method and UI tool. Do this before implementing each corresponding feature.
- [ ] Empirical usage ranking: no telemetry was found or reviewed; roadmap ranking is an explicit product judgment.

## Licensing boundary

The inspected source headers state EUPL 1.2. [GeoGebra's license](https://github.com/geogebra/legal/blob/main/geogebra_license.md) distinguishes EUPL source from materials and language/UI assets with other restrictions. GeoGebraX currently uses MIT and must avoid copying/adapting GeoGebra code or assets without a separate license decision and attribution review. The Rust work here uses independent mathematical designs; third-party crate licenses must be reviewed when dependencies are added.
