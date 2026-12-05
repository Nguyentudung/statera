use std::{cell::Cell, rc::Rc};

use gpui::{
    App, Application, Bounds, Context, FocusHandle, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, PathBuilder, Pixels, Point, Render, ScrollWheelEvent, TextRun,
    Window, WindowBounds, WindowOptions, canvas, div, hsla, point, prelude::*, px, rgb, size,
};

use crate::{
    rendering::{Scene, StrokeKind, color_for_index, prepare_scene},
    state::DesktopState,
};
use geogebrax_core::viewport::Point2;

struct DesktopView {
    state: DesktopState,
    input: String,
    focus: FocusHandle,
    dragging: Option<Point<Pixels>>,
    graph_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl DesktopView {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            state: DesktopState::with_examples(),
            input: String::new(),
            focus: cx.focus_handle(),
            dragging: None,
            graph_bounds: Rc::new(Cell::new(None)),
        }
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        if self.state.submit(&self.input).is_ok() {
            self.input.clear();
        }
        cx.notify();
    }

    fn on_key(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "enter" => self.submit(cx),
            "backspace" => {
                self.input.pop();
                cx.notify();
            }
            "escape" => {
                self.input.clear();
                self.state.error = None;
                cx.notify();
            }
            _ if !event.keystroke.modifiers.control && !event.keystroke.modifiers.platform => {
                if let Some(ch) = event.keystroke.key_char.as_deref()
                    && ch.chars().all(|c| !c.is_control())
                {
                    self.input.push_str(ch);
                    cx.notify();
                }
            }
            _ => {}
        }
    }

    fn on_drag_start(&mut self, event: &MouseDownEvent, _: &mut Window, _: &mut Context<Self>) {
        self.dragging = Some(event.position);
    }

    fn on_drag_move(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(previous) = self.dragging.replace(event.position) {
            self.state.camera.pan(
                (event.position.x - previous.x).into(),
                (event.position.y - previous.y).into(),
            );
            cx.notify();
        } else {
            self.dragging = None;
        }
    }

    fn on_drag_end(&mut self, _: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        self.dragging = None;
    }

    fn on_zoom(&mut self, event: &ScrollWheelEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(bounds) = self.graph_bounds.get() else {
            return;
        };
        let delta = event.delta.pixel_delta(px(16.));
        let factor = (f64::from(delta.y) * 0.0015).exp();
        let anchor = Point2 {
            x: (event.position.x - bounds.origin.x).into(),
            y: (event.position.y - bounds.origin.y).into(),
        };
        self.zoom_graph(factor, anchor, cx);
    }

    fn zoom_graph(&mut self, factor: f64, anchor: Point2, cx: &mut Context<Self>) {
        let Some(bounds) = self.graph_bounds.get() else {
            return;
        };
        self.state.camera.zoom_at(
            factor,
            anchor,
            bounds.size.width.into(),
            bounds.size.height.into(),
        );
        cx.notify();
    }

    fn zoom_center(&mut self, factor: f64, cx: &mut Context<Self>) {
        let Some(bounds) = self.graph_bounds.get() else {
            return;
        };
        self.zoom_graph(
            factor,
            Point2 {
                x: f64::from(bounds.size.width) / 2.0,
                y: f64::from(bounds.size.height) / 2.0,
            },
            cx,
        );
    }

    fn reset_view(&mut self, cx: &mut Context<Self>) {
        self.state.camera.reset();
        cx.notify();
    }
}

fn zoom_button(
    label: &'static str,
    id: &'static str,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .h(px(30.))
        .min_w(px(30.))
        .px_2()
        .flex()
        .items_center()
        .justify_center()
        .bg(rgb(0xffffff))
        .text_color(rgb(0x33445b))
        .text_sm()
        .border_1()
        .border_color(rgb(0xd4dce7))
        .rounded_md()
        .cursor_pointer()
        .hover(|style| style.bg(rgb(0xeaf1fb)))
        .active(|style| style.bg(rgb(0xd5e4fa)))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(on_click)
        .child(label)
}

fn paint_scene(scene: Scene, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    for stroke in scene.strokes {
        if stroke.points.len() < 2 {
            continue;
        }
        let width = match stroke.kind {
            StrokeKind::Grid => 1.0,
            StrokeKind::Axis => 1.5,
            StrokeKind::Function(_) => stroke.width,
        };
        let mut path = PathBuilder::stroke(px(width));
        for (index, point_) in stroke.points.into_iter().enumerate() {
            let screen = point(
                bounds.origin.x + px(point_.x as f32),
                bounds.origin.y + px(point_.y as f32),
            );
            if index == 0 {
                path.move_to(screen);
            } else {
                path.line_to(screen);
            }
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, rgb(stroke.color));
        }
    }
    for label in scene.labels {
        let run = TextRun {
            len: label.text.len(),
            font: gpui::font("Arial"),
            color: hsla(0.61, 0.13, 0.38, 1.0),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let line = window
            .text_system()
            .shape_line(label.text.into(), px(11.), &[run], None);
        let at = point(
            bounds.origin.x + px(label.position.x as f32),
            bounds.origin.y + px(label.position.y as f32),
        );
        let _ = line.paint(at, px(14.), window, cx);
    }
    for (index, issue) in scene.issues.into_iter().take(3).enumerate() {
        let run = TextRun {
            len: issue.len(),
            font: gpui::font("Arial"),
            color: hsla(0.01, 0.65, 0.38, 1.0),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let line = window
            .text_system()
            .shape_line(issue.into(), px(12.), &[run], None);
        let at = point(
            bounds.origin.x + px(12.),
            bounds.origin.y + px(18. + index as f32 * 18.),
        );
        let _ = line.paint(at, px(16.), window, cx);
    }
}

impl Render for DesktopView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = cx.entity();
        let graph_bounds = self.graph_bounds.clone();
        let graph = div()
            .flex_1()
            .h_full()
            .relative()
            .bg(rgb(0xffffff))
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_drag_start))
            .on_mouse_move(cx.listener(Self::on_drag_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_drag_end))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_drag_end))
            .on_scroll_wheel(cx.listener(Self::on_zoom))
            .child(
                canvas(
                    move |bounds, _, cx| {
                        graph_bounds.set(Some(bounds));
                        prepare_scene(
                            &root.read(cx).state,
                            bounds.size.width.into(),
                            bounds.size.height.into(),
                        )
                    },
                    move |bounds, scene, window, cx| paint_scene(scene, bounds, window, cx),
                )
                .size_full(),
            )
            .child(
                div()
                    .absolute()
                    .top_3()
                    .right_3()
                    .flex()
                    .gap_1()
                    .p_1()
                    .bg(rgb(0xf7f9fc))
                    .rounded_md()
                    .child(zoom_button(
                        "−",
                        "zoom-out",
                        cx.listener(|this, _, _, cx| this.zoom_center(1.0 / 1.25, cx)),
                    ))
                    .child(zoom_button(
                        "+",
                        "zoom-in",
                        cx.listener(|this, _, _, cx| this.zoom_center(1.25, cx)),
                    ))
                    .child(zoom_button(
                        "Reset",
                        "zoom-reset",
                        cx.listener(|this, _, _, cx| this.reset_view(cx)),
                    )),
            );

        let mut algebra = div()
            .w(px(260.))
            .h_full()
            .flex()
            .flex_col()
            .bg(rgb(0xf7f9fc))
            .border_r_1()
            .border_color(rgb(0xdce2ea))
            .child(
                div()
                    .px_4()
                    .py_3()
                    .text_sm()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(0x263348))
                    .child("Algebra"),
            );
        for (index, (id, label, status)) in self.state.functions().enumerate() {
            let selected = self.state.selected == Some(id);
            let color = color_for_index(index);
            let source = self
                .state
                .construction
                .expression_source(id)
                .ok()
                .flatten()
                .unwrap_or("?");
            let parameter = self
                .state
                .construction
                .function_parameter(id)
                .ok()
                .flatten()
                .unwrap_or("x");
            let detail = match status {
                geogebrax_core::construction::ObjectStatus::Valid(_) => {
                    format!("{label}({parameter}) = {source}")
                }
                _ => format!("{label}({parameter}) = {source}  •  undefined"),
            };
            algebra = algebra.child(
                div()
                    .px_4()
                    .py_2()
                    .flex()
                    .items_center()
                    .gap_2()
                    .bg(rgb(if selected { 0xe7eefb } else { 0xf7f9fc }))
                    .id(("function", id.0))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.state.selected = Some(id);
                        cx.notify();
                    }))
                    .child(div().w(px(10.)).h(px(10.)).bg(rgb(color)))
                    .child(div().text_sm().text_color(rgb(0x263348)).child(detail)),
            );
        }
        algebra = algebra.child(div().flex_1());
        if self.state.selected.is_some() {
            algebra = algebra.child(
                div()
                    .px_4()
                    .py_3()
                    .text_sm()
                    .text_color(rgb(0xb13e36))
                    .id("delete")
                    .on_click(cx.listener(|this, _, _, cx| {
                        let _ = this.state.delete_selected();
                        cx.notify();
                    }))
                    .child("Delete selected function"),
            );
        }

        let input_text = if self.input.is_empty() {
            "Try f(x) = x^2".to_string()
        } else {
            format!("{}│", self.input)
        };
        let input = div()
            .h(px(54.))
            .w_full()
            .flex()
            .items_center()
            .gap_3()
            .px_4()
            .bg(rgb(0xf7f9fc))
            .border_t_1()
            .border_color(rgb(0xdce2ea))
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child("Input"),
            )
            .child(
                div()
                    .flex_1()
                    .px_3()
                    .py_2()
                    .bg(rgb(0xffffff))
                    .border_1()
                    .border_color(rgb(0xcbd4e2))
                    .track_focus(&self.focus)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, _| window.focus(&this.focus)),
                    )
                    .on_key_down(cx.listener(Self::on_key))
                    .child(input_text),
            )
            .child(
                div()
                    .px_3()
                    .py_2()
                    .bg(rgb(0x285bb6))
                    .text_color(rgb(0xffffff))
                    .id("submit")
                    .on_click(cx.listener(|this, _, _, cx| this.submit(cx)))
                    .child("Enter"),
            );
        let error = self.state.error.as_ref().map(|message| {
            div()
                .px_4()
                .py_1()
                .bg(rgb(0xffefed))
                .text_color(rgb(0x9e3027))
                .text_sm()
                .child(message.clone())
        });
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0xffffff))
            .text_color(rgb(0x263348))
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .flex()
                    .overflow_hidden()
                    .child(algebra)
                    .child(graph),
            )
            .children(error)
            .child(input)
    }
}

pub fn run() {
    #[cfg(target_os = "linux")]
    if !std::env::var_os("DISPLAY").is_some_and(|value| !value.is_empty()) {
        eprintln!("GeoGebraX requires an X11 or XWayland DISPLAY for native window decorations");
        std::process::exit(1);
    }
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1100.), px(720.)), cx);
        let window = cx
            .open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(680.), px(450.))),
                    titlebar: Some(gpui::TitlebarOptions {
                        title: Some("GeoGebraX".into()),
                        ..Default::default()
                    }),
                    window_decorations: Some(gpui::WindowDecorations::Server),
                    ..Default::default()
                },
                |_, cx| cx.new(DesktopView::new),
            )
            .expect("failed to open GeoGebraX window");
        window
            .update(cx, |view, window, _| window.focus(&view.focus))
            .expect("failed to focus input bar");
        cx.activate(true);
    });
}
