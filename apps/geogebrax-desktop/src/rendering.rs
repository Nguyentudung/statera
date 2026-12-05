use crate::state::DesktopState;
use geogebrax_core::construction::{MathType, MathValue, ObjectId, ObjectStatus};
use geogebrax_core::graph::{SamplingConfig, sample_function_in_bounds};
use geogebrax_core::viewport::Point2;

const CURVE_COLORS: [u32; 6] = [0x285bb6, 0xd34e3a, 0x229269, 0x8b55ac, 0xd08724, 0x318b9d];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrokeKind {
    Grid,
    Axis,
    Function(ObjectId),
    Geometry(ObjectId),
}

pub struct Stroke {
    pub kind: StrokeKind,
    pub color: u32,
    pub width: f32,
    pub points: Vec<Point2>,
}

pub struct Label {
    pub text: String,
    pub position: Point2,
}

#[derive(Default)]
pub struct Scene {
    pub strokes: Vec<Stroke>,
    pub fills: Vec<Vec<Point2>>,
    pub markers: Vec<(Point2, u32)>,
    pub labels: Vec<Label>,
    pub issues: Vec<String>,
}

fn grid_step(scale: f64) -> f64 {
    let raw = 72.0 / scale;
    let power = 10.0_f64.powf(raw.log10().floor());
    let mantissa = raw / power;
    power
        * if mantissa <= 1.0 {
            1.0
        } else if mantissa <= 2.0 {
            2.0
        } else if mantissa <= 5.0 {
            5.0
        } else {
            10.0
        }
}

fn stroke(scene: &mut Scene, kind: StrokeKind, color: u32, width: f32, a: Point2, b: Point2) {
    scene.strokes.push(Stroke {
        kind,
        color,
        width,
        points: vec![a, b],
    });
}

fn axis_label(value: f64) -> String {
    if value.abs() < 1e-10 {
        "0".into()
    } else {
        format!("{value:.4}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    }
}

/// Prepares screen-space drawing data from core samples. No expression math lives here.
pub fn prepare_scene(state: &DesktopState, width: f64, height: f64) -> Scene {
    let mut scene = Scene::default();
    if width < 1.0 || height < 1.0 || !width.is_finite() || !height.is_finite() {
        return scene;
    }
    let camera = state.camera;
    let bounds = camera.bounds(width, height);
    let x_step = grid_step(camera.x_scale);
    let y_step = grid_step(camera.y_scale);
    let axis_y = camera
        .world_to_screen(Point2 { x: 0.0, y: 0.0 }, width, height)
        .y;
    let axis_x = camera
        .world_to_screen(Point2 { x: 0.0, y: 0.0 }, width, height)
        .x;
    let label_y = axis_y.clamp(12.0, height - 18.0);
    let label_x = axis_x.clamp(6.0, width - 46.0);
    let x_start = (bounds.x_min / x_step).ceil() as i64;
    let x_end = (bounds.x_max / x_step).floor() as i64;
    for tick in x_start..=x_end.min(x_start + 500) {
        let x = tick as f64 * x_step;
        let sx = camera
            .world_to_screen(Point2 { x, y: 0.0 }, width, height)
            .x;
        if tick != 0 {
            if state.show_grid {
                stroke(
                    &mut scene,
                    StrokeKind::Grid,
                    0xe6eaf0,
                    1.0,
                    Point2 { x: sx, y: 0.0 },
                    Point2 { x: sx, y: height },
                );
            }
            if state.show_axes {
                scene.labels.push(Label {
                    text: axis_label(x),
                    position: Point2 {
                        x: sx + 3.0,
                        y: label_y + 3.0,
                    },
                });
            }
        }
    }
    let y_start = (bounds.y_min / y_step).ceil() as i64;
    let y_end = (bounds.y_max / y_step).floor() as i64;
    for tick in y_start..=y_end.min(y_start + 500) {
        let y = tick as f64 * y_step;
        let sy = camera
            .world_to_screen(Point2 { x: 0.0, y }, width, height)
            .y;
        if tick != 0 {
            if state.show_grid {
                stroke(
                    &mut scene,
                    StrokeKind::Grid,
                    0xe6eaf0,
                    1.0,
                    Point2 { x: 0.0, y: sy },
                    Point2 { x: width, y: sy },
                );
            }
            if state.show_axes {
                scene.labels.push(Label {
                    text: axis_label(y),
                    position: Point2 {
                        x: label_x + 5.0,
                        y: sy + 3.0,
                    },
                });
            }
        }
    }
    if state.show_axes && (0.0..=height).contains(&axis_y) {
        stroke(
            &mut scene,
            StrokeKind::Axis,
            0x7f8b9c,
            1.5,
            Point2 { x: 0.0, y: axis_y },
            Point2 {
                x: width,
                y: axis_y,
            },
        );
    }
    if state.show_axes && (0.0..=width).contains(&axis_x) {
        stroke(
            &mut scene,
            StrokeKind::Axis,
            0x7f8b9c,
            1.5,
            Point2 { x: axis_x, y: 0.0 },
            Point2 {
                x: axis_x,
                y: height,
            },
        );
    }
    if state.show_axes && (0.0..=width).contains(&axis_x) && (0.0..=height).contains(&axis_y) {
        scene.labels.push(Label {
            text: "0".into(),
            position: Point2 {
                x: axis_x + 5.0,
                y: axis_y + 5.0,
            },
        });
    }

    let config = SamplingConfig {
        width_px: width.round().clamp(1.0, u32::MAX as f64) as u32,
        height_px: height.round().clamp(1.0, u32::MAX as f64) as u32,
        ..SamplingConfig::default()
    };
    for (color_index, object) in state
        .construction
        .objects()
        .filter(|object| object.kind == MathType::Function1)
        .enumerate()
    {
        if !state.is_visible(object.id) {
            continue;
        }
        let color = if state.selected == Some(object.id) {
            0xe28c24
        } else {
            CURVE_COLORS[color_index % CURVE_COLORS.len()]
        };
        if !matches!(object.status, ObjectStatus::Valid(_)) {
            continue;
        }
        match sample_function_in_bounds(&state.construction, object.id, bounds, config) {
            Ok(curve) => {
                for segment in curve.segments {
                    let points = segment
                        .points
                        .into_iter()
                        .map(|point| camera.world_to_screen(point, width, height))
                        .collect::<Vec<_>>();
                    append_clipped(
                        &mut scene,
                        StrokeKind::Function(object.id),
                        color,
                        &points,
                        width,
                        height,
                    );
                }
                if state.selected == Some(object.id) {
                    for stroke in scene
                        .strokes
                        .iter_mut()
                        .rev()
                        .take_while(|stroke| stroke.kind == StrokeKind::Function(object.id))
                    {
                        stroke.width = 3.0;
                    }
                }
                if curve.truncated {
                    scene
                        .issues
                        .push(format!("{}: graph sampling limit reached", object.label));
                }
            }
            Err(error) => scene.issues.push(format!("{}: {error:?}", object.label)),
        }
    }
    let extent = (width / camera.x_scale + height / camera.y_scale) * 4.0;
    for object in state.construction.objects() {
        if !state.is_visible(object.id) {
            continue;
        }
        let ObjectStatus::Valid(value) = &object.status else {
            continue;
        };
        let color = if state.selected == Some(object.id) {
            0xe28c24
        } else {
            0x26836c
        };
        let line_width = if state.selected == Some(object.id) {
            3.0
        } else {
            2.0
        };
        let add_line = |a: Point2, b: Point2, scene: &mut Scene| {
            let a = camera.world_to_screen(a, width, height);
            let b = camera.world_to_screen(b, width, height);
            if let Some((a, b)) = clip(a, b, width, height) {
                scene.strokes.push(Stroke {
                    kind: StrokeKind::Geometry(object.id),
                    color,
                    width: line_width,
                    points: vec![a, b],
                });
            }
        };
        match value {
            MathValue::Point2(p) => {
                let screen = camera.world_to_screen(*p, width, height);
                if (0.0..=width).contains(&screen.x) && (0.0..=height).contains(&screen.y) {
                    scene.markers.push((screen, color));
                    scene.labels.push(Label {
                        text: object.label.clone(),
                        position: Point2 {
                            x: screen.x + 8.0,
                            y: screen.y - 7.0,
                        },
                    });
                }
            }
            MathValue::Segment2(a, b) => add_line(*a, *b, &mut scene),
            MathValue::Line2(line) => {
                add_line(line.point_at(-extent), line.point_at(extent), &mut scene)
            }
            MathValue::Ray2(line) => add_line(line.origin, line.point_at(extent), &mut scene),
            MathValue::Circle2(circle) => {
                let n = (std::f64::consts::TAU * circle.radius * camera.x_scale.max(camera.y_scale)
                    / 6.0)
                    .ceil()
                    .clamp(48.0, 512.0) as usize;
                let mut path = Vec::with_capacity(n + 1);
                for i in 0..=n {
                    let angle = std::f64::consts::TAU * i as f64 / n as f64;
                    path.push(camera.world_to_screen(
                        Point2 {
                            x: circle.center.x + circle.radius * angle.cos(),
                            y: circle.center.y + circle.radius * angle.sin(),
                        },
                        width,
                        height,
                    ));
                }
                append_clipped(
                    &mut scene,
                    StrokeKind::Geometry(object.id),
                    color,
                    &path,
                    width,
                    height,
                );
            }
            MathValue::Polygon2(polygon) => {
                let points: Vec<_> = polygon
                    .vertices
                    .iter()
                    .map(|p| camera.world_to_screen(*p, width, height))
                    .collect();
                scene.fills.push(points.clone());
                for (a, b) in points.iter().zip(points.iter().cycle().skip(1)) {
                    if let Some((a, b)) = clip(*a, *b, width, height) {
                        scene.strokes.push(Stroke {
                            kind: StrokeKind::Geometry(object.id),
                            color,
                            width: line_width,
                            points: vec![a, b],
                        });
                    }
                }
            }
            MathValue::Intersections2(points) => {
                for p in points {
                    let screen = camera.world_to_screen(*p, width, height);
                    if (0.0..=width).contains(&screen.x) && (0.0..=height).contains(&screen.y) {
                        scene.markers.push((screen, color));
                    }
                }
            }
            _ => {}
        }
    }
    scene
}

fn append_clipped(
    scene: &mut Scene,
    kind: StrokeKind,
    color: u32,
    points: &[Point2],
    width: f64,
    height: f64,
) {
    let mut current = Vec::new();
    for pair in points.windows(2) {
        if let Some((a, b)) = clip(pair[0], pair[1], width, height) {
            if current.last().is_some_and(|last: &Point2| {
                (last.x - a.x).abs() > 1e-6 || (last.y - a.y).abs() > 1e-6
            }) {
                scene.strokes.push(Stroke {
                    kind,
                    color,
                    width: 2.0,
                    points: std::mem::take(&mut current),
                });
            }
            if current.is_empty() {
                current.push(a);
            }
            current.push(b);
        } else if current.len() >= 2 {
            scene.strokes.push(Stroke {
                kind,
                color,
                width: 2.0,
                points: std::mem::take(&mut current),
            });
        }
    }
    if current.len() >= 2 {
        scene.strokes.push(Stroke {
            kind,
            color,
            width: 2.0,
            points: current,
        });
    }
}

/// Liang-Barsky clipping, preserving separate segments at discontinuities.
fn clip(a: Point2, b: Point2, width: f64, height: f64) -> Option<(Point2, Point2)> {
    if !a.x.is_finite() || !a.y.is_finite() || !b.x.is_finite() || !b.y.is_finite() {
        return None;
    }
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let mut low: f64 = 0.0;
    let mut high: f64 = 1.0;
    for (p, q) in [
        (-dx, a.x),
        (dx, width - a.x),
        (-dy, a.y),
        (dy, height - a.y),
    ] {
        if p == 0.0 {
            if q < 0.0 {
                return None;
            }
        } else {
            let t = q / p;
            if p < 0.0 {
                low = low.max(t);
            } else {
                high = high.min(t);
            }
        }
    }
    if low > high {
        return None;
    }
    Some((
        Point2 {
            x: a.x + low * dx,
            y: a.y + low * dy,
        },
        Point2 {
            x: a.x + high * dx,
            y: a.y + high * dy,
        },
    ))
}

pub fn color_for_index(index: usize) -> u32 {
    CURVE_COLORS[index % CURVE_COLORS.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graph_data_preparation_keeps_discontinuities_separate() {
        let mut state = DesktopState::empty();
        let id = state.submit("f(x) = 1/x").unwrap();
        let scene = prepare_scene(&state, 800.0, 600.0);
        let lines: Vec<_> = scene
            .strokes
            .iter()
            .filter(|s| s.kind == StrokeKind::Function(id))
            .collect();
        assert!(lines.len() >= 2);
        assert!(
            lines
                .iter()
                .all(|line| line.points.iter().all(|p| p.x < 400.0)
                    || line.points.iter().all(|p| p.x > 400.0))
        );
    }

    #[test]
    fn clipping_limits_screen_coordinates() {
        let clipped = clip(
            Point2 { x: -10.0, y: 20.0 },
            Point2 { x: 110.0, y: 20.0 },
            100.0,
            100.0,
        )
        .unwrap();
        assert_eq!(clipped.0.x, 0.0);
        assert_eq!(clipped.1.x, 100.0);
    }

    #[test]
    fn geometry_scene_preparation_and_selection() {
        let mut state = DesktopState::empty();
        let a = state.submit("A = Point(0, 0)").unwrap();
        state.submit("B = Point(2, 0)").unwrap();
        state.submit("C = Point(0, 2)").unwrap();
        let polygon = state.submit("poly = Polygon(A, B, C)").unwrap();
        state.submit("s = Segment(A, B)").unwrap();
        let scene = prepare_scene(&state, 800.0, 600.0);
        assert_eq!(scene.fills.len(), 1);
        assert_eq!(scene.markers.len(), 3);
        assert!(
            scene
                .strokes
                .iter()
                .any(|stroke| stroke.kind == StrokeKind::Geometry(polygon))
        );
        state.selected = Some(a);
        let selected = prepare_scene(&state, 800.0, 600.0);
        assert_ne!(scene.markers[0].1, selected.markers[0].1);
    }

    #[test]
    fn visibility_axes_and_grid_are_independent() {
        let mut state = DesktopState::empty();
        let f = state.submit("f(x) = x^2").unwrap();
        let p = state.submit("P = Point(1, 1)").unwrap();
        let before = prepare_scene(&state, 800.0, 600.0);
        assert!(
            before
                .strokes
                .iter()
                .any(|s| s.kind == StrokeKind::Function(f))
        );
        assert_eq!(before.markers.len(), 1);
        state.toggle_visibility(f).unwrap();
        state.toggle_visibility(p).unwrap();
        let hidden = prepare_scene(&state, 800.0, 600.0);
        assert!(
            !hidden
                .strokes
                .iter()
                .any(|s| s.kind == StrokeKind::Function(f))
        );
        assert!(hidden.markers.is_empty());
        assert!(hidden.strokes.iter().any(|s| s.kind == StrokeKind::Grid));
        state.toggle_grid();
        state.toggle_axes();
        let blank = prepare_scene(&state, 800.0, 600.0);
        assert!(
            !blank
                .strokes
                .iter()
                .any(|s| matches!(s.kind, StrokeKind::Grid | StrokeKind::Axis))
        );
        assert!(blank.labels.is_empty());
    }

    #[test]
    #[ignore]
    fn large_construction_scene_benchmark() {
        for count in [100, 1_000, 5_000] {
            let mut state = DesktopState::empty();
            for index in 0..count {
                state
                    .construction
                    .add_point(
                        &format!("P{index}"),
                        Point2 {
                            x: (index % 100) as f64 / 10.0,
                            y: (index / 100) as f64 / 10.0,
                        },
                    )
                    .unwrap();
            }
            let start = std::time::Instant::now();
            for _ in 0..10 {
                std::hint::black_box(prepare_scene(&state, 1100.0, 650.0));
            }
            println!(
                "{count} points: {:.3} ms/CPU scene",
                start.elapsed().as_secs_f64() * 100.0
            );
        }
    }

    #[test]
    #[ignore]
    fn geometry_scene_preparation_benchmark() {
        let mut state = DesktopState::empty();
        let a = state.submit("A = Point(0, 0)").unwrap();
        for i in 0..500 {
            let label = format!("P{i}");
            let point = state
                .construction
                .add_point(
                    &label,
                    Point2 {
                        x: i as f64 / 50.0,
                        y: 1.0,
                    },
                )
                .unwrap();
            state
                .construction
                .add_two_point_geometry(&format!("s{i}"), MathType::Segment2, a, point)
                .unwrap();
        }
        let start = std::time::Instant::now();
        for _ in 0..100 {
            std::hint::black_box(prepare_scene(&state, 1000.0, 700.0));
        }
        println!(
            "500 segments, 100 CPU scene preparations: {:.3} ms/scene",
            start.elapsed().as_secs_f64() * 10.0
        );
    }

    /// Repeatable local benchmark; run explicitly with `cargo test --release ... --ignored`.
    #[test]
    #[ignore]
    fn scene_preparation_benchmark() {
        let mut state = DesktopState::with_examples();
        state.submit("h(x) = 1/x").unwrap();
        let start = std::time::Instant::now();
        for _ in 0..200 {
            std::hint::black_box(prepare_scene(&state, 1100.0, 650.0));
        }
        println!(
            "scene preparation (3 functions, 1100x650): {:?}/frame",
            start.elapsed() / 200
        );
    }
}
