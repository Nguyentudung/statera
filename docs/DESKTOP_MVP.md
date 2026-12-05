# Desktop graphing MVP

Run from the workspace root:

```sh
cargo run --release -p geogebrax-desktop
```

On Linux, an X11 or XWayland `DISPLAY` is required so the window manager can draw the native title bar. Ubuntu GNOME Wayland sessions normally provide XWayland as `DISPLAY=:0`; this application selects that backend even when `WAYLAND_DISPLAY` is also set. A Wayland-only session without XWayland is currently unsupported.

The initial window shows `f(x) = x^2` and `g(x) = sin(x)`. The Input Bar is hidden by default; show it through **View → Input Bar** or the `ƒx` control at the right of the toolbar. Enter another definition such as `h(x) = 2*x+3` and press Enter or click Enter. Submitting a name already in use redefines that function while keeping its ID. Click an object in Algebra View and choose **Edit → Delete selected object** or the delete action below the list. Drag the graphics view to pan; use the wheel to zoom around the pointer. The small toolbar in the graph's upper-right corner zooms out (`−`), zooms in (`+`), or restores the initial view (Reset).

The coordinate plane shows axes, a dynamically spaced grid, numeric coordinate labels, and distinct curve colors. The graph uses the core adaptive sampler and leaves gaps at undefined values and detected discontinuities. A function whose dependencies are deleted becomes undefined according to the construction model. Errors are displayed above the input bar.

The main toolbar now has compact tool icons above both views. The Line toolbox dropdown offers Line and Segment. Select Point and click empty space to make a free point. Segment, Line and Circle select two points (clicking empty space creates a point first). Polygon collects vertices and closes when you click its first vertex again after at least three vertices. Move selects and drags free points; dragging empty canvas space pans. Algebra's colored dots hide/show objects without deleting them. Geometry and function strokes can be selected in Graphics View, with Algebra selection synchronized. The optional input also accepts `A = Point(1, 2)`, `s = Segment(A, B)`, `l = Line(A, B)`, `c = Circle(A, 2)`, and `p = Polygon(A, B, C)`. See [GEOMETRY_ENGINE.md](GEOMETRY_ENGINE.md) for the complete command list and limitations.

The desktop crate has tests for camera transforms, cursor-anchored zoom, panning, function submission/redefinition/deletion, clipped screen paths, and discontinuity separation. Interactive behavior must also be checked by launching the native window on a supported desktop session.

On 2026-12-05 the application was launched on Ubuntu GNOME through XWayland and the full 1100×720 logical window was captured and inspected. The Algebra View, input bar, coordinate grid and labels, and seeded parabola and sine curve were visible. Automated desktop event injection did not provide reliable evidence for mouse pan/zoom or text entry, so those interactions remain a manual verification item; the camera and submission logic have unit tests.

The later title-bar refinement removed the application-drawn header. GPUI sets the native window title to `GeoGebraX`; on Linux, the X11/XWayland window manager supplies its frame. The graph toolbar remains anchored to the upper-right of the Graphics View as its size changes. Camera tests cover zoom in/out, reset, repeated zoom bounds, and coordinate transforms.

For this refinement, the X11 window manager reported `WM_NAME = GeoGebraX` and a 74-pixel top frame extent. Client-area captures at 1100×720 and 800×500 logical pixels showed no custom header, the graph toolbar in the upper-right, the curves and grid, and the input bar at the bottom. This XWayland session does not expose GNOME's outer frame in the client capture, and synthetic pointer events did not move the compositor pointer. Native control appearance and live toolbar/wheel/drag clicks therefore still need a manual desktop check.

## Decoration backend investigation

The session has `XDG_SESSION_TYPE=wayland`, `WAYLAND_DISPLAY=wayland-0`, `DISPLAY=:0`, and no `GDK_BACKEND`. Before the backend fix, GPUI 0.2.2 preferred Wayland when both display variables were set. A `WAYLAND_DEBUG=1` launch showed that GNOME did not advertise `zxdg_decoration_manager_v1`; GPUI could not negotiate a server-drawn Wayland frame. Earlier agent launches removed `WAYLAND_DISPLAY` and therefore selected XWayland, which received a native window-manager frame.

The desktop build now enables GPUI's X11 feature without its default Wayland feature. Both `cargo run --release -p geogebrax-desktop` and `./target/release/geogebrax-desktop` were launched with the normal session variables intact. In each run the X11 window manager reported `WM_NAME = GeoGebraX`, a 74-pixel top frame, and minimize, maximize, and close as allowed actions. This proves both commands select the same decorated XWayland path in this session. Client-area capture cannot show the compositor's actual frame buttons; their visual appearance remains unverified. `DISPLAY` is required on Linux; a Wayland-only session without XWayland is unsupported.

## Scene preparation benchmark

Run the ignored release benchmark explicitly:

```sh
cargo test --release -p geogebrax-desktop rendering::tests::scene_preparation_benchmark -- --ignored --nocapture
```

It prepares 200 scenes at 1100×650 mathematical viewport pixels with `x^2`, `sin(x)`, and `1/x`, including core sampling, screen conversion, grid generation, and clipping. It excludes GPU paint, input latency, and window startup. Interpret the average as a local baseline, not a cross-machine target.

Local result on 2026-12-05, Intel Core Ultra 5 322, x86_64, Rust 1.99.1: **100.337 µs per scene** (200 iterations, optimized build). This measures scene preparation only; no frame-time claim follows from it.

Current scope: explicit one-variable functions, basic numeric input, no save/open, undo/redo, advanced geometry, CAS, 3D, or polished text editing. The Input Bar is optional but its editor is still append-only and has no IME support. The Algebra list uses GPUI `uniform_list` for visible-range rendering and independent wheel/trackpad scrolling; large-list interaction and scrollbar appearance have not yet been manually verified. Graph sampling is heuristic near difficult poles and narrow features, as described in [FUNCTION_ENGINE.md](FUNCTION_ENGINE.md). The window opens at 1100×720, resizes, and requests a 680×450 minimum size from the platform.

For the new shell, a GPUI window was launched and its 1100×720 and 800×500 logical client areas captured. The native title bar, menu/tool rows, hidden Input Bar and graph layout were visible at both sizes. The smaller size was temporary and the default 1100×720 was restored. Automated mouse injection did not reliably target XWayland in this session, so menu/dropdown clicks and live scrolling are not counted as verified. A release CPU benchmark of point-only scene preparation at 1100×650 took 0.014, 0.057 and 0.422 ms per scene at 100, 1,000 and 5,000 points respectively (10 runs each, local Intel Core Ultra 5 322); this excludes list layout and GPU paint. Run `cargo test --release -p geogebrax-desktop large_construction_scene_benchmark -- --ignored --nocapture` to repeat it.
