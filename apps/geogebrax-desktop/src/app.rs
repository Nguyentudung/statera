use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
    rc::Rc,
};

use gpui::{
    App, Application, Bounds, Context, FocusHandle, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, PathBuilder, Pixels, Point, Render, ScrollWheelEvent, TextRun,
    UniformListScrollHandle, Window, WindowBounds, WindowOptions, canvas, div, hsla, point,
    prelude::*, px, rgb, size, uniform_list,
};

use crate::{
    rendering::{Scene, StrokeKind, color_for_index, prepare_scene},
    state::DesktopState,
};
use geogebrax_core::construction::{Construction, MathType, MathValue, ObjectId, ObjectStatus};
use geogebrax_core::viewport::Point2;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tool {
    Move,
    Point,
    Segment,
    Line,
    Circle,
    Polygon,
}

impl Tool {
    fn icon(self) -> &'static str {
        match self {
            Self::Move => "↖",
            Self::Point => "●",
            Self::Segment => "╱",
            Self::Line => "↔",
            Self::Circle => "◯",
            Self::Polygon => "⬡",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Move => "↖ Move",
            Self::Point => "• Point",
            Self::Segment => "— Segment",
            Self::Line => "↔ Line",
            Self::Circle => "○ Circle",
            Self::Polygon => "⬡ Polygon",
        }
    }

    fn hint(self) -> &'static str {
        match self {
            Self::Move => "Select or drag a point; drag empty space to pan",
            Self::Point => "Click to create or select a point",
            Self::Segment => "Choose two points for a segment",
            Self::Line => "Choose two points for an infinite line",
            Self::Circle => "Choose a center and a point on the circle",
            Self::Polygon => "Choose vertices; click the first again to close",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ToolGroup {
    Move,
    Point,
    Line,
    Circle,
    Polygon,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AlgebraSort {
    Construction,
    Type,
    Dependency,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum AlgebraGroup {
    Functions,
    Points,
    Lines,
    Circles,
    Polygons,
    Other,
    Free,
    Dependent,
}

impl AlgebraGroup {
    fn label(self) -> &'static str {
        match self {
            Self::Functions => "Functions",
            Self::Points => "Points",
            Self::Lines => "Lines and segments",
            Self::Circles => "Circles",
            Self::Polygons => "Polygons",
            Self::Other => "Other objects",
            Self::Free => "Free objects",
            Self::Dependent => "Dependent objects",
        }
    }

    fn from_type(kind: MathType) -> Self {
        match kind {
            MathType::Function1 => Self::Functions,
            MathType::Point2 | MathType::Point3 => Self::Points,
            MathType::Line2 | MathType::Segment2 | MathType::Ray2 | MathType::Vector2 => {
                Self::Lines
            }
            MathType::Circle2 => Self::Circles,
            MathType::Polygon2 => Self::Polygons,
            _ => Self::Other,
        }
    }

    fn order(self) -> usize {
        match self {
            Self::Functions => 0,
            Self::Points => 1,
            Self::Lines => 2,
            Self::Circles => 3,
            Self::Polygons => 4,
            Self::Other => 5,
            Self::Free => 0,
            Self::Dependent => 1,
        }
    }
}

#[derive(Clone, Copy)]
enum AlgebraRow {
    Header(AlgebraGroup),
    Object { id: ObjectId, color: u32 },
}

fn algebra_rows(
    construction: &Construction,
    sort: AlgebraSort,
    collapsed: &HashSet<AlgebraGroup>,
) -> Vec<AlgebraRow> {
    let mut function_index = 0;
    let mut entries: Vec<_> = construction
        .objects()
        .map(|object| {
            let color = if object.kind == MathType::Function1 {
                let color = color_for_index(function_index);
                function_index += 1;
                color
            } else {
                0x26836c
            };
            let group = match sort {
                AlgebraSort::Type => AlgebraGroup::from_type(object.kind),
                AlgebraSort::Dependency => {
                    if construction
                        .dependencies(object.id)
                        .is_ok_and(|deps| deps.is_empty())
                    {
                        AlgebraGroup::Free
                    } else {
                        AlgebraGroup::Dependent
                    }
                }
                AlgebraSort::Construction => AlgebraGroup::Other,
            };
            (object.id, color, group)
        })
        .collect();
    if sort != AlgebraSort::Construction {
        entries.sort_by_key(|(_, _, group)| group.order());
    }
    let mut rows = Vec::with_capacity(entries.len() + 6);
    let mut previous_group = None;
    for (id, color, group) in entries {
        if sort != AlgebraSort::Construction && previous_group != Some(group) {
            rows.push(AlgebraRow::Header(group));
            previous_group = Some(group);
        }
        if sort == AlgebraSort::Construction || !collapsed.contains(&group) {
            rows.push(AlgebraRow::Object { id, color });
        }
    }
    rows
}

impl ToolGroup {
    const ALL: [Self; 5] = [
        Self::Move,
        Self::Point,
        Self::Line,
        Self::Circle,
        Self::Polygon,
    ];

    fn tools(self) -> &'static [Tool] {
        match self {
            Self::Move => &[Tool::Move],
            Self::Point => &[Tool::Point],
            Self::Line => &[Tool::Line, Tool::Segment],
            Self::Circle => &[Tool::Circle],
            Self::Polygon => &[Tool::Polygon],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Menu {
    File,
    Edit,
    View,
    Options,
    Tools,
    Window,
    Help,
}

impl Menu {
    const ALL: [Self; 7] = [
        Self::File,
        Self::Edit,
        Self::View,
        Self::Options,
        Self::Tools,
        Self::Window,
        Self::Help,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::File => "File",
            Self::Edit => "Edit",
            Self::View => "View",
            Self::Options => "Options",
            Self::Tools => "Tools",
            Self::Window => "Window",
            Self::Help => "Help",
        }
    }

    fn actions(self) -> &'static [MenuAction] {
        match self {
            Self::File => &[MenuAction::New],
            Self::Edit => &[MenuAction::DeleteSelected],
            Self::View => &[
                MenuAction::ToggleAlgebra,
                MenuAction::ToggleGraphics,
                MenuAction::ToggleInput,
                MenuAction::ResetView,
            ],
            Self::Options => &[MenuAction::ToggleAxes, MenuAction::ToggleGrid],
            Self::Tools => &[
                MenuAction::ChooseTool(Tool::Move),
                MenuAction::ChooseTool(Tool::Point),
                MenuAction::ChooseTool(Tool::Line),
                MenuAction::ChooseTool(Tool::Segment),
                MenuAction::ChooseTool(Tool::Circle),
                MenuAction::ChooseTool(Tool::Polygon),
            ],
            Self::Window => &[
                MenuAction::AlgebraPerspective,
                MenuAction::GeometryPerspective,
            ],
            Self::Help => &[MenuAction::About, MenuAction::ToolHelp],
        }
    }
}

#[derive(Clone, Copy)]
enum MenuAction {
    New,
    DeleteSelected,
    ToggleAlgebra,
    ToggleGraphics,
    ToggleInput,
    ResetView,
    ToggleAxes,
    ToggleGrid,
    ChooseTool(Tool),
    AlgebraPerspective,
    GeometryPerspective,
    About,
    ToolHelp,
}

impl MenuAction {
    fn label(self) -> &'static str {
        match self {
            Self::New => "New construction",
            Self::DeleteSelected => "Delete selected object",
            Self::ToggleAlgebra => "Algebra View",
            Self::ToggleGraphics => "Graphics View",
            Self::ToggleInput => "Input Bar",
            Self::ResetView => "Reset Graphics View",
            Self::ToggleAxes => "Show axes",
            Self::ToggleGrid => "Show grid",
            Self::ChooseTool(tool) => tool.label(),
            Self::AlgebraPerspective => "Algebra perspective",
            Self::GeometryPerspective => "Geometry perspective",
            Self::About => "About GeoGebraX",
            Self::ToolHelp => "Current tool help",
        }
    }
}

struct ToolTooltip(&'static str);

impl Render for ToolTooltip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_2()
            .py_1()
            .bg(rgb(0x263348))
            .text_color(rgb(0xffffff))
            .text_sm()
            .rounded_md()
            .child(self.0)
    }
}

struct CachedScene {
    camera: crate::state::Camera,
    revision: u64,
    selected: Option<ObjectId>,
    appearance_revision: u64,
    width: f64,
    height: f64,
    scene: Rc<Scene>,
}

struct DesktopView {
    state: DesktopState,
    input: String,
    focus: FocusHandle,
    dragging: Option<Point<Pixels>>,
    dragging_point: Option<ObjectId>,
    tool: Tool,
    pending: Vec<ObjectId>,
    graph_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    scene_cache: Rc<RefCell<Option<CachedScene>>>,
    algebra_scroll: UniformListScrollHandle,
    show_algebra: bool,
    show_graphics: bool,
    show_input: bool,
    menu_open: Option<Menu>,
    toolbox_open: Option<ToolGroup>,
    help_message: Option<String>,
    algebra_sort: AlgebraSort,
    collapsed_groups: HashSet<AlgebraGroup>,
    context_object: Option<(ObjectId, Point<Pixels>)>,
}

impl DesktopView {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            state: DesktopState::with_examples(),
            input: String::new(),
            focus: cx.focus_handle(),
            dragging: None,
            dragging_point: None,
            tool: Tool::Move,
            pending: Vec::new(),
            graph_bounds: Rc::new(Cell::new(None)),
            scene_cache: Rc::new(RefCell::new(None)),
            algebra_scroll: UniformListScrollHandle::new(),
            show_algebra: true,
            show_graphics: true,
            show_input: false,
            menu_open: None,
            toolbox_open: None,
            help_message: None,
            algebra_sort: AlgebraSort::Construction,
            collapsed_groups: HashSet::new(),
            context_object: None,
        }
    }

    fn apply_menu_action(&mut self, action: MenuAction, cx: &mut Context<Self>) {
        self.menu_open = None;
        self.context_object = None;
        match action {
            MenuAction::New => {
                self.state = DesktopState::empty();
                self.input.clear();
                self.pending.clear();
                self.tool = Tool::Move;
                self.scene_cache.borrow_mut().take();
            }
            MenuAction::DeleteSelected => {
                let _ = self.state.delete_selected();
            }
            MenuAction::ToggleAlgebra => {
                if self.show_algebra || self.show_graphics {
                    self.show_algebra = !self.show_algebra;
                }
            }
            MenuAction::ToggleGraphics => {
                if self.show_graphics || self.show_algebra {
                    self.show_graphics = !self.show_graphics;
                }
            }
            MenuAction::ToggleInput => self.show_input = !self.show_input,
            MenuAction::ResetView => self.state.camera.reset(),
            MenuAction::ToggleAxes => self.state.toggle_axes(),
            MenuAction::ToggleGrid => self.state.toggle_grid(),
            MenuAction::ChooseTool(tool) => {
                self.tool = tool;
                self.pending.clear();
            }
            MenuAction::AlgebraPerspective => {
                self.show_algebra = true;
                self.show_graphics = true;
                self.state.show_axes = true;
                self.state.appearance_revision += 1;
            }
            MenuAction::GeometryPerspective => {
                self.show_algebra = false;
                self.show_graphics = true;
                self.state.show_grid = true;
                self.state.appearance_revision += 1;
            }
            MenuAction::About => {
                self.help_message = Some(format!("GeoGebraX {}", env!("CARGO_PKG_VERSION")));
            }
            MenuAction::ToolHelp => self.help_message = Some(self.tool.hint().into()),
        }
        cx.notify();
    }

    fn action_checked(&self, action: MenuAction) -> bool {
        match action {
            MenuAction::ToggleAlgebra => self.show_algebra,
            MenuAction::ToggleGraphics => self.show_graphics,
            MenuAction::ToggleInput => self.show_input,
            MenuAction::ToggleAxes => self.state.show_axes,
            MenuAction::ToggleGrid => self.state.show_grid,
            MenuAction::ChooseTool(tool) => self.tool == tool,
            _ => false,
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
                self.pending.clear();
                self.tool = Tool::Move;
                self.menu_open = None;
                self.toolbox_open = None;
                self.help_message = None;
                self.context_object = None;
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

    fn graph_position(&self, position: Point<Pixels>) -> Option<(Point2, f64, f64)> {
        let bounds = self.graph_bounds.get()?;
        let local = Point2 {
            x: (position.x - bounds.origin.x).into(),
            y: (position.y - bounds.origin.y).into(),
        };
        Some((local, bounds.size.width.into(), bounds.size.height.into()))
    }

    fn hit_point(&self, local: Point2, width: f64, height: f64) -> Option<ObjectId> {
        self.state.construction.objects().find_map(|obj| {
            if !self.state.is_visible(obj.id) {
                return None;
            }
            let ObjectStatus::Valid(MathValue::Point2(p)) = obj.status else {
                return None;
            };
            let screen = self.state.camera.world_to_screen(p, width, height);
            ((screen.x - local.x).hypot(screen.y - local.y) <= 10.0).then_some(obj.id)
        })
    }

    fn next_label(&self, prefix: &str) -> String {
        (1..)
            .map(|n| format!("{prefix}{n}"))
            .find(|label| self.state.construction.by_label(label).is_none())
            .unwrap()
    }

    fn create_point(&mut self, world: Point2) -> Option<ObjectId> {
        let label = self.next_label("P");
        self.state.construction.add_point(&label, world).ok()
    }

    fn geometry_click(&mut self, local: Point2, width: f64, height: f64) {
        let world = self.state.camera.screen_to_world(local, width, height);
        let id = self
            .hit_point(local, width, height)
            .or_else(|| self.create_point(world));
        let Some(id) = id else {
            return;
        };
        if self.tool == Tool::Point {
            self.state.selected = Some(id);
            return;
        }
        if self.tool == Tool::Polygon && self.pending.len() >= 3 && self.pending[0] == id {
            let label = self.next_label("poly");
            let result = self.state.construction.add_polygon(&label, &self.pending);
            self.pending.clear();
            self.finish_geometry(result);
            return;
        }
        if self.pending.last() == Some(&id) {
            return;
        }
        self.pending.push(id);
        if self.pending.len() == 2 && self.tool != Tool::Polygon {
            let a = self.pending[0];
            let b = self.pending[1];
            let result = match self.tool {
                Tool::Segment => self.state.construction.add_two_point_geometry(
                    &self.next_label("s"),
                    MathType::Segment2,
                    a,
                    b,
                ),
                Tool::Line => self.state.construction.add_two_point_geometry(
                    &self.next_label("l"),
                    MathType::Line2,
                    a,
                    b,
                ),
                Tool::Circle => self
                    .state
                    .construction
                    .add_circle_points(&self.next_label("c"), &[a, b]),
                _ => unreachable!(),
            };
            self.pending.clear();
            self.finish_geometry(result);
        }
    }

    fn finish_geometry(
        &mut self,
        result: Result<ObjectId, geogebrax_core::construction::ConstructionError>,
    ) {
        match result {
            Ok(id) => {
                self.state.selected = Some(id);
                self.state.error = None;
            }
            Err(error) => self.state.error = Some(format!("{error:?}")),
        }
    }

    fn on_drag_start(&mut self, event: &MouseDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.context_object = None;
        let Some((local, width, height)) = self.graph_position(event.position) else {
            return;
        };
        if self.tool != Tool::Move {
            self.geometry_click(local, width, height);
            cx.notify();
            return;
        }
        if let Some(id) = self.hit_point(local, width, height) {
            self.state.selected = Some(id);
            if self.state.construction.is_free_point(id) {
                self.dragging_point = Some(id);
            }
            cx.notify();
        } else if let Some(id) = self.scene_cache.borrow().as_ref().and_then(|cache| {
            (cache.width == width
                && cache.height == height
                && cache.revision == self.state.construction.revision()
                && cache.appearance_revision == self.state.appearance_revision
                && cache.camera == self.state.camera)
                .then(|| hit_stroke(&cache.scene, local))
                .flatten()
        }) {
            self.state.selected = Some(id);
            cx.notify();
        } else {
            self.dragging = Some(event.position);
        }
    }

    fn on_drag_move(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(id) = self.dragging_point {
            if let Some((local, width, height)) = self.graph_position(event.position) {
                let world = self.state.camera.screen_to_world(local, width, height);
                let _ = self.state.construction.set_point(id, world);
                cx.notify();
            }
            return;
        }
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
        self.dragging_point = None;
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

fn hit_stroke(scene: &Scene, position: Point2) -> Option<ObjectId> {
    scene
        .strokes
        .iter()
        .filter_map(|stroke| {
            let id = match stroke.kind {
                StrokeKind::Function(id) | StrokeKind::Geometry(id) => id,
                StrokeKind::Grid | StrokeKind::Axis => return None,
            };
            let closest = stroke
                .points
                .windows(2)
                .map(|pair| {
                    let (a, b) = (pair[0], pair[1]);
                    let dx = b.x - a.x;
                    let dy = b.y - a.y;
                    let length_squared = dx * dx + dy * dy;
                    let t = if length_squared > 0.0 {
                        ((position.x - a.x) * dx + (position.y - a.y) * dy) / length_squared
                    } else {
                        0.0
                    }
                    .clamp(0.0, 1.0);
                    (position.x - (a.x + t * dx)).hypot(position.y - (a.y + t * dy))
                })
                .fold(f64::INFINITY, f64::min);
            (closest <= 7.0).then_some((id, closest))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(id, _)| id)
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

fn algebra_detail(
    construction: &geogebrax_core::construction::Construction,
    object: &geogebrax_core::construction::ObjectRecord,
) -> String {
    let detail = if object.kind == MathType::Function1 {
        let source = construction
            .expression_source(object.id)
            .ok()
            .flatten()
            .unwrap_or("?");
        let parameter = construction
            .function_parameter(object.id)
            .ok()
            .flatten()
            .unwrap_or("x");
        format!("{}({parameter}) = {source}", object.label)
    } else {
        match &object.status {
            ObjectStatus::Valid(MathValue::Point2(p)) => {
                format!("{} = ({:.3}, {:.3})", object.label, p.x, p.y)
            }
            ObjectStatus::Valid(MathValue::Circle2(c)) => {
                format!("{} : Circle  r={:.3}", object.label, c.radius)
            }
            ObjectStatus::Valid(MathValue::Segment2(a, b)) => {
                match geogebrax_core::geometry::distance(*a, *b) {
                    Ok(length) => format!("{} : Segment  length={length:.3}", object.label),
                    Err(_) => format!("{} : Segment  length undefined", object.label),
                }
            }
            ObjectStatus::Valid(MathValue::Polygon2(p)) => format!(
                "{} : Polygon  A={:.3}  P={:.3}",
                object.label, p.area, p.perimeter
            ),
            ObjectStatus::Valid(MathValue::Intersections2(points)) => {
                format!("{} : {} intersection(s)", object.label, points.len())
            }
            _ => format!("{} : {:?}", object.label, object.kind),
        }
    };
    if matches!(object.status, ObjectStatus::Valid(_)) {
        detail
    } else {
        format!("{detail} • undefined")
    }
}

fn paint_scene(scene: &Scene, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    for polygon in &scene.fills {
        let mut path = PathBuilder::fill();
        for (index, p) in polygon.iter().enumerate() {
            let at = point(
                bounds.origin.x + px(p.x as f32),
                bounds.origin.y + px(p.y as f32),
            );
            if index == 0 {
                path.move_to(at);
            } else {
                path.line_to(at);
            }
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, hsla(0.45, 0.5, 0.7, 0.18));
        }
    }
    for (p, color) in &scene.markers {
        let mut path = PathBuilder::fill();
        let center = point(
            bounds.origin.x + px(p.x as f32),
            bounds.origin.y + px(p.y as f32),
        );
        for i in 0..16 {
            let angle = std::f32::consts::TAU * i as f32 / 16.0;
            let at = point(
                center.x + px(5.0 * angle.cos()),
                center.y + px(5.0 * angle.sin()),
            );
            if i == 0 {
                path.move_to(at);
            } else {
                path.line_to(at);
            }
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, rgb(*color));
        }
    }
    for stroke in &scene.strokes {
        if stroke.points.len() < 2 {
            continue;
        }
        let width = match stroke.kind {
            StrokeKind::Grid => 1.0,
            StrokeKind::Axis => 1.5,
            StrokeKind::Function(_) => stroke.width,
            StrokeKind::Geometry(_) => stroke.width,
        };
        let mut path = PathBuilder::stroke(px(width));
        for (index, point_) in stroke.points.iter().enumerate() {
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
    for label in &scene.labels {
        let run = TextRun {
            len: label.text.len(),
            font: gpui::font("Arial"),
            color: hsla(0.61, 0.13, 0.38, 1.0),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let line =
            window
                .text_system()
                .shape_line(label.text.clone().into(), px(11.), &[run], None);
        let at = point(
            bounds.origin.x + px(label.position.x as f32),
            bounds.origin.y + px(label.position.y as f32),
        );
        let _ = line.paint(at, px(14.), window, cx);
    }
    for (index, issue) in scene.issues.iter().take(3).enumerate() {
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
            .shape_line(issue.clone().into(), px(12.), &[run], None);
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
        let scene_cache = self.scene_cache.clone();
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
                        let view = root.read(cx);
                        let state = &view.state;
                        let width: f64 = bounds.size.width.into();
                        let height: f64 = bounds.size.height.into();
                        let mut cache = scene_cache.borrow_mut();
                        if let Some(cached) = cache.as_ref()
                            && cached.camera == state.camera
                            && cached.revision == state.construction.revision()
                            && cached.selected == state.selected
                            && cached.appearance_revision == state.appearance_revision
                            && cached.width == width
                            && cached.height == height
                        {
                            return cached.scene.clone();
                        }
                        let scene = Rc::new(prepare_scene(state, width, height));
                        *cache = Some(CachedScene {
                            camera: state.camera,
                            revision: state.construction.revision(),
                            selected: state.selected,
                            appearance_revision: state.appearance_revision,
                            width,
                            height,
                            scene: scene.clone(),
                        });
                        scene
                    },
                    move |bounds, scene, window, cx| paint_scene(&scene, bounds, window, cx),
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
        let mut menu_bar = div()
            .h(px(29.))
            .w_full()
            .flex()
            .items_center()
            .bg(rgb(0xf8f9fb))
            .border_b_1()
            .border_color(rgb(0xdce2ea));
        for (index, menu) in Menu::ALL.into_iter().enumerate() {
            let mut header = div()
                .id(("menu", index))
                .relative()
                .h_full()
                .px_3()
                .flex()
                .items_center()
                .text_sm()
                .cursor_pointer()
                .bg(rgb(if self.menu_open == Some(menu) {
                    0xe7eefb
                } else {
                    0xf8f9fb
                }))
                .hover(|style| style.bg(rgb(0xeaf1fb)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.menu_open = (this.menu_open != Some(menu)).then_some(menu);
                    this.toolbox_open = None;
                    cx.notify();
                }))
                .child(menu.label());
            if self.menu_open == Some(menu) {
                let mut popup = div()
                    .absolute()
                    .top(px(28.))
                    .left_0()
                    .w(px(220.))
                    .p_1()
                    .flex()
                    .flex_col()
                    .bg(rgb(0xffffff))
                    .border_1()
                    .border_color(rgb(0xcbd4e2))
                    .shadow_md();
                for (action_index, action) in menu.actions().iter().copied().enumerate() {
                    let checked = self.action_checked(action);
                    popup = popup.child(
                        div()
                            .id(("menu-action", index * 20 + action_index))
                            .h(px(31.))
                            .px_2()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_sm()
                            .cursor_pointer()
                            .hover(|style| style.bg(rgb(0xeaf1fb)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.apply_menu_action(action, cx);
                                cx.stop_propagation();
                            }))
                            .child(if checked { "✓" } else { " " })
                            .child(action.label()),
                    );
                }
                header = header.child(popup);
            }
            menu_bar = menu_bar.child(header);
        }

        let mut tool_bar = div()
            .h(px(43.))
            .w_full()
            .flex()
            .items_center()
            .gap_2()
            .px_2()
            .bg(rgb(0xf8f9fb))
            .border_b_1()
            .border_color(rgb(0xdce2ea));
        for (index, group) in ToolGroup::ALL.into_iter().enumerate() {
            let active = group.tools().contains(&self.tool);
            let primary = if active { self.tool } else { group.tools()[0] };
            let mut toolbox = div()
                .relative()
                .h(px(32.))
                .flex()
                .items_center()
                .bg(rgb(if active { 0xd5e4fa } else { 0xffffff }))
                .border_1()
                .border_color(rgb(if active { 0x92b2e8 } else { 0xdce2ea }))
                .rounded_md();
            toolbox = toolbox.child(
                div()
                    .id(("tool-primary", index))
                    .h_full()
                    .w(px(34.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_lg()
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(0xeaf1fb)))
                    .tooltip(move |_, cx| cx.new(|_| ToolTooltip(primary.hint())).into())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.tool = primary;
                        this.pending.clear();
                        this.toolbox_open = None;
                        cx.notify();
                    }))
                    .child(primary.icon()),
            );
            if group.tools().len() > 1 {
                toolbox = toolbox.child(
                    div()
                        .id(("tool-dropdown", index))
                        .h_full()
                        .w(px(16.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_xs()
                        .cursor_pointer()
                        .hover(|style| style.bg(rgb(0xeaf1fb)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.toolbox_open = (this.toolbox_open != Some(group)).then_some(group);
                            this.menu_open = None;
                            cx.notify();
                        }))
                        .child("▾"),
                );
            }
            if self.toolbox_open == Some(group) {
                let mut popup = div()
                    .absolute()
                    .top(px(31.))
                    .left_0()
                    .w(px(185.))
                    .p_1()
                    .flex()
                    .flex_col()
                    .bg(rgb(0xffffff))
                    .border_1()
                    .border_color(rgb(0xcbd4e2))
                    .shadow_md();
                for (tool_index, tool) in group.tools().iter().copied().enumerate() {
                    popup = popup.child(
                        div()
                            .id(("tool-choice", index * 10 + tool_index))
                            .h(px(30.))
                            .px_2()
                            .flex()
                            .items_center()
                            .text_sm()
                            .cursor_pointer()
                            .hover(|style| style.bg(rgb(0xeaf1fb)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.tool = tool;
                                this.pending.clear();
                                this.toolbox_open = None;
                                cx.stop_propagation();
                                cx.notify();
                            }))
                            .child(tool.label()),
                    );
                }
                toolbox = toolbox.child(popup);
            }
            tool_bar = tool_bar.child(toolbox);
        }
        tool_bar = tool_bar.child(div().flex_1()).child(
            div()
                .id("show-input")
                .px_2()
                .py_1()
                .text_sm()
                .cursor_pointer()
                .hover(|style| style.bg(rgb(0xeaf1fb)))
                .tooltip(|_, cx| cx.new(|_| ToolTooltip("Show or hide the Input Bar")).into())
                .on_click(cx.listener(|this, _, _, cx| {
                    this.show_input = !this.show_input;
                    cx.notify();
                }))
                .child("ƒx"),
        );

        let mut sorting_controls = div().flex().items_center().gap_1();
        for (index, sort, label) in [
            (0, AlgebraSort::Construction, "Order"),
            (1, AlgebraSort::Type, "Type"),
            (2, AlgebraSort::Dependency, "Deps"),
        ] {
            sorting_controls = sorting_controls.child(
                div()
                    .id(("algebra-sort", index as usize))
                    .px_1()
                    .py_1()
                    .text_xs()
                    .cursor_pointer()
                    .bg(rgb(if self.algebra_sort == sort {
                        0xd5e4fa
                    } else {
                        0xf7f9fc
                    }))
                    .hover(|style| style.bg(rgb(0xeaf1fb)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.algebra_sort = sort;
                        cx.notify();
                    }))
                    .child(label),
            );
        }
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
                    .h(px(39.))
                    .px_3()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_sm()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(0x263348))
                    .child("Algebra")
                    .child(sorting_controls),
            );
        let rows = Rc::new(algebra_rows(
            &self.state.construction,
            self.algebra_sort,
            &self.collapsed_groups,
        ));
        let count = rows.len();
        let list =
            uniform_list(
                "algebra-list",
                count,
                cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                    range
                        .map(|index| match rows[index] {
                            AlgebraRow::Header(group) => {
                                let collapsed = this.collapsed_groups.contains(&group);
                                div()
                                    .id(("algebra-group", group.order()))
                                    .h(px(34.))
                                    .w_full()
                                    .px_3()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_sm()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .bg(rgb(0xeef2f7))
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if !this.collapsed_groups.insert(group) {
                                            this.collapsed_groups.remove(&group);
                                        }
                                        cx.notify();
                                    }))
                                    .child(if collapsed { "▸" } else { "▾" })
                                    .child(group.label())
                            }
                            AlgebraRow::Object { id, color } => {
                                let object = this.state.construction.get(id).unwrap();
                                let selected = this.state.selected == Some(id);
                                let visible = this.state.is_visible(id);
                                let detail = algebra_detail(&this.state.construction, object);
                                div()
                                    .id(("algebra-row", id.0))
                                    .h(px(34.))
                                    .w_full()
                                    .px_3()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .bg(rgb(if selected { 0xe7eefb } else { 0xf7f9fc }))
                                    .hover(|style| style.bg(rgb(0xeaf1fb)))
                                    .on_mouse_down(
                                        MouseButton::Right,
                                        cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                            this.state.selected = Some(id);
                                            this.context_object = Some((id, event.position));
                                            cx.stop_propagation();
                                            cx.notify();
                                        }),
                                    )
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.state.selected = Some(id);
                                        this.context_object = None;
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .id(("visibility", id.0))
                                            .w(px(16.))
                                            .h(px(16.))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                                cx.stop_propagation()
                                            })
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                let _ = this.state.toggle_visibility(id);
                                                cx.stop_propagation();
                                                cx.notify();
                                            }))
                                            .child(
                                                div().w(px(10.)).h(px(10.)).rounded_full().bg(rgb(
                                                    if visible { color } else { 0xc2c8d0 },
                                                )),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(rgb(0x263348))
                                            .overflow_hidden()
                                            .child(detail),
                                    )
                            }
                        })
                        .collect::<Vec<_>>()
                }),
            )
            .track_scroll(self.algebra_scroll.clone())
            .h_full();
        algebra = algebra.child(div().flex_1().min_h(px(0.)).overflow_hidden().child(list));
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
                    .child("Delete selected object"),
            );
        }

        let input_text = if self.input.is_empty() {
            "Try f(x) = x^2 or A = Point(1, 2)".to_string()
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
        let context_menu = self.context_object.and_then(|(id, position)| {
            self.state.construction.get(id).map(|_| {
                let visibility_label = if self.state.is_visible(id) {
                    "Hide object"
                } else {
                    "Show object"
                };
                div()
                    .absolute()
                    .left(position.x)
                    .top(position.y)
                    .w(px(170.))
                    .p_1()
                    .flex()
                    .flex_col()
                    .bg(rgb(0xffffff))
                    .border_1()
                    .border_color(rgb(0xcbd4e2))
                    .shadow_md()
                    .child(
                        div()
                            .id("context-visibility")
                            .px_2()
                            .py_2()
                            .text_sm()
                            .cursor_pointer()
                            .hover(|style| style.bg(rgb(0xeaf1fb)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let _ = this.state.toggle_visibility(id);
                                this.context_object = None;
                                cx.stop_propagation();
                                cx.notify();
                            }))
                            .child(visibility_label),
                    )
                    .child(
                        div()
                            .id("context-delete")
                            .px_2()
                            .py_2()
                            .text_sm()
                            .cursor_pointer()
                            .hover(|style| style.bg(rgb(0xeaf1fb)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.state.selected = Some(id);
                                let _ = this.state.delete_selected();
                                this.context_object = None;
                                cx.stop_propagation();
                                cx.notify();
                            }))
                            .child("Delete object"),
                    )
            })
        });
        div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .bg(rgb(0xffffff))
            .text_color(rgb(0x263348))
            .child(menu_bar)
            .child(tool_bar)
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .flex()
                    .overflow_hidden()
                    .children(self.show_algebra.then_some(algebra))
                    .children(self.show_graphics.then_some(graph)),
            )
            .child(
                div()
                    .h(px(25.))
                    .w_full()
                    .px_3()
                    .flex()
                    .items_center()
                    .text_xs()
                    .bg(rgb(0xf8f9fb))
                    .border_t_1()
                    .border_color(rgb(0xdce2ea))
                    .child(
                        self.help_message
                            .clone()
                            .unwrap_or_else(|| self.tool.hint().into()),
                    ),
            )
            .children(error)
            .children(self.show_input.then_some(input))
            .children(context_menu)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graphical_hit_test_selects_only_drawn_objects() {
        let id = ObjectId(17);
        let scene = Scene {
            strokes: vec![
                crate::rendering::Stroke {
                    kind: StrokeKind::Grid,
                    color: 0,
                    width: 1.0,
                    points: vec![Point2 { x: 0.0, y: 10.0 }, Point2 { x: 100.0, y: 10.0 }],
                },
                crate::rendering::Stroke {
                    kind: StrokeKind::Function(id),
                    color: 0,
                    width: 2.0,
                    points: vec![Point2 { x: 20.0, y: 20.0 }, Point2 { x: 80.0, y: 20.0 }],
                },
            ],
            ..Scene::default()
        };
        assert_eq!(hit_stroke(&scene, Point2 { x: 50.0, y: 24.0 }), Some(id));
        assert_eq!(hit_stroke(&scene, Point2 { x: 50.0, y: 10.0 }), None);
        assert_eq!(hit_stroke(&scene, Point2 { x: 50.0, y: 40.0 }), None);
    }

    #[test]
    fn algebra_rows_use_metadata_and_collapse_without_changing_construction() {
        let mut construction = Construction::new();
        let function = construction.define_function("f(x) = x^2").unwrap();
        let a = construction
            .add_point("A", Point2 { x: 0.0, y: 0.0 })
            .unwrap();
        let b = construction
            .add_point("B", Point2 { x: 1.0, y: 1.0 })
            .unwrap();
        let line = construction
            .add_two_point_geometry("l", MathType::Line2, a, b)
            .unwrap();
        let collapsed = HashSet::new();
        let order = algebra_rows(&construction, AlgebraSort::Construction, &collapsed);
        assert_eq!(order.len(), 4);
        assert!(matches!(order[0], AlgebraRow::Object { id, .. } if id == function));
        let by_type = algebra_rows(&construction, AlgebraSort::Type, &collapsed);
        assert!(matches!(
            by_type[0],
            AlgebraRow::Header(AlgebraGroup::Functions)
        ));
        assert!(matches!(
            by_type[2],
            AlgebraRow::Header(AlgebraGroup::Points)
        ));
        assert!(matches!(
            by_type[5],
            AlgebraRow::Header(AlgebraGroup::Lines)
        ));
        let mut collapsed = HashSet::new();
        collapsed.insert(AlgebraGroup::Points);
        let hidden_group = algebra_rows(&construction, AlgebraSort::Type, &collapsed);
        assert!(
            hidden_group
                .iter()
                .any(|row| matches!(row, AlgebraRow::Header(AlgebraGroup::Points)))
        );
        assert!(
            !hidden_group
                .iter()
                .any(|row| matches!(row, AlgebraRow::Object { id, .. } if *id == a))
        );
        let by_dependency = algebra_rows(&construction, AlgebraSort::Dependency, &HashSet::new());
        assert!(
            by_dependency
                .iter()
                .any(|row| matches!(row, AlgebraRow::Header(AlgebraGroup::Dependent)))
        );
        assert!(
            by_dependency
                .iter()
                .any(|row| matches!(row, AlgebraRow::Object { id, .. } if *id == line))
        );
        assert_eq!(construction.objects().count(), 4);
    }

    #[test]
    #[ignore]
    fn large_algebra_index_benchmark() {
        for count in [100, 1_000, 5_000] {
            let mut construction = Construction::new();
            for index in 0..count {
                construction
                    .add_point(
                        &format!("P{index}"),
                        Point2 {
                            x: index as f64,
                            y: 0.0,
                        },
                    )
                    .unwrap();
            }
            let start = std::time::Instant::now();
            for _ in 0..100 {
                std::hint::black_box(algebra_rows(
                    &construction,
                    AlgebraSort::Type,
                    &HashSet::new(),
                ));
            }
            println!(
                "{count} objects: {:.3} µs/algebra index",
                start.elapsed().as_secs_f64() * 10_000.0
            );
        }
    }
}
