# GeoGebra-inspired desktop interface

## Reference and implementation boundary

The primary reference is [GeoGebra Classic](https://www.geogebra.org/classic) and its official [Algebra View](https://geogebra.github.io/docs/manual/en/Algebra_View/), [Toolbar](https://geogebra.github.io/docs/manual/en/Toolbar/), [Input Bar](https://geogebra.github.io/docs/manual/en/Input_Bar/), and [Perspectives](https://geogebra.github.io/docs/manual/en/Perspectives/) documentation. The official desktop screenshot shows a narrow menu row, compact toolbox row, left Algebra View, large Graphics View and bottom input. GeoGebra's manuals describe a type-organized, collapsible Algebra View and grouped toolboxes. GeoGebraX recreates workflow and hierarchy with original GPUI components; no reference code, artwork, branding or icons are copied.

## Vertical slice plan

1. **Shell and navigation:** preserve the native title bar; place menu and compact toolboxes above the Algebra/Graphics split; make the Algebra list independently scrollable and virtualized; hide the Input Bar by default and let users reveal it.
2. **Object management:** visibility, synchronized selection, grouping/sorting, object menus and Graphics settings. Display only mathematical values and supported actions.
3. **Input and notation:** optional keyboard, supported-command suggestions, cursor-aware editing, AST-based typesetting and structured document persistence. LaTeX is a serialization/display layer, never the construction registry.
4. **History and properties:** reversible creation, edits, movement and style changes; meaningful object Properties UI.
5. **Verification:** tests at 100/1,000/5,000 objects, CPU scene and scroll measurements, real-window screenshots at normal and small sizes, and manual interaction checks.

## Current implementation status

The current shell preserves native window decorations and places a compact seven-heading menu and icon toolboxes above the Algebra/Graphics split. The Line toolbox exposes Line and Segment through a dropdown. Only working actions appear: New, Delete selected, view toggles, grid/axes controls, tool selection, Algebra/Geometry perspectives, and informational Help. The Input Bar starts hidden and can be shown from View or the toolbar. Algebra uses GPUI `uniform_list` with a persistent scroll handle and renders only the visible range. Each row has a visibility toggle; hidden objects remain in the construction and keep their dependencies. Canvas stroke hit testing selects drawn functions and geometry, and points can still be dragged.

The current menu intentionally omits unsupported Open/Save/Export, Undo/Redo, settings, and keyboard actions. The Algebra View does not yet group or sort by type/dependency, offer an object context menu, or show a scrollbar that has been visually verified with a large construction. The Input Bar still has basic append-only text handling; virtual keyboard, autocomplete, typesetting, LaTeX persistence, and document round trips are planned. Object Properties, history, and layout preference persistence are not implemented. No claim of full GeoGebra fidelity or verified scrolling smoothness follows from the shell screenshot or CPU scene benchmark.

### Verification boundary

A real GPUI window was launched and captured at 1100×720 and 800×500 logical pixels. The captures show the native title bar, compact menu/tool row, Algebra/Graphics split, graph, zoom controls, and hidden Input Bar without layout overflow. The smaller size was a temporary launch configuration; the default was restored to 1100×720. Automated pointer injection into this Wayland/XWayland desktop was unreliable; menu, dropdown, scrolling, drag, and input clicks still need a manual interaction pass. Release CPU scene preparation with 100/1,000/5,000 points took 0.014/0.057/0.422 ms per scene on the local Intel Core Ultra 5 322, ten iterations per size. This excludes GPUI list layout, GPU paint, and scrolling latency.
