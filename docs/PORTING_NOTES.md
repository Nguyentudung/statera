# Porting notes and provenance

## Method

Read the [source architecture log](GEOGEBRA_ARCHITECTURE.md) and review feature-specific source/tests before each implementation. Preserve observable mathematics, not Java object structure. Record incompatibilities and edge cases alongside tests. Current Rust code is independently designed from mathematical definitions; no GeoGebra source or assets are copied.

| Concern | GeoGebra observation | Rust decision / open work |
| --- | --- | --- |
| Input | `Parser.jj` and `AlgebraProcessor` parse/dispatch broad syntax | Start with explicit scalar grammar; grow via tests; do not claim GeoGebra syntax parity |
| Dependencies | `GeoElement.updateCascade`, `AlgoElement` inputs/outputs | Stable IDs and DAG, incremental topological recompute in next slice |
| Graphing | `CurvePlotter` with recursive segment and interval plotting support | Independently design adaptive/domain-safe sampling and test gaps before UI wiring |
| Files | `.ggb` ZIP contains `geogebra.xml` and other entries | Versioned native format first; import/export separately |
| Undo | `DefaultUndoManager` stores XML state; other action classes exist | Choose Rust history representation after document model exists |
| CAS | Giac bridge and CAS classes | Assess engine integration/license and numerical/symbolic boundaries in Phase 2 |

## Compatibility and license log

- Reference commit: `58065d34c06115adfafac84a93390f6e39c36799`.
- GeoGebra source file headers and [current license text](https://github.com/geogebra/legal/blob/main/geogebra_license.md) identify EUPL 1.2 for source, with distinct terms for UI assets, language files, installers and services. GeoGebraX's MIT license does not itself authorize incorporating those assets or EUPL-derived code without review. Keep copied assets/code out of the project by default.
- No third-party Rust dependencies in foundation increment. Review SPDX/license and transitive dependencies for every future crate.
- Comparative behavior still to verify: implicit multiplication, angle units, log conventions, branch cuts, discontinuity thresholds, precision formatting and `.ggb` compatibility.
