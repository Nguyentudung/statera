use geogebrax_core::construction::{Construction, ConstructionError, ObjectId, ObjectStatus};
use geogebrax_core::graph::GraphBounds;
use geogebrax_core::viewport::Point2;
use std::collections::HashSet;

/// View-only transform; mathematical definitions remain in `Construction`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    pub center: Point2,
    pub x_scale: f64,
    pub y_scale: f64,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            center: Point2 { x: 0.0, y: 0.0 },
            x_scale: 72.0,
            y_scale: 72.0,
        }
    }
}

impl Camera {
    pub fn world_to_screen(self, point: Point2, width: f64, height: f64) -> Point2 {
        Point2 {
            x: width / 2.0 + (point.x - self.center.x) * self.x_scale,
            y: height / 2.0 - (point.y - self.center.y) * self.y_scale,
        }
    }

    pub fn screen_to_world(self, point: Point2, width: f64, height: f64) -> Point2 {
        Point2 {
            x: self.center.x + (point.x - width / 2.0) / self.x_scale,
            y: self.center.y - (point.y - height / 2.0) / self.y_scale,
        }
    }

    pub fn bounds(self, width: f64, height: f64) -> GraphBounds {
        let left = self.screen_to_world(Point2 { x: 0.0, y: height }, width, height);
        let right = self.screen_to_world(Point2 { x: width, y: 0.0 }, width, height);
        GraphBounds {
            x_min: left.x,
            x_max: right.x,
            y_min: left.y,
            y_max: right.y,
        }
    }

    pub fn pan(&mut self, dx: f64, dy: f64) {
        if dx.is_finite() && dy.is_finite() {
            self.center.x -= dx / self.x_scale;
            self.center.y += dy / self.y_scale;
        }
    }

    pub fn zoom_at(&mut self, factor: f64, anchor: Point2, width: f64, height: f64) {
        if !factor.is_finite() || factor <= 0.0 {
            return;
        }
        let before = self.screen_to_world(anchor, width, height);
        let minimum = (4.0 / self.x_scale).max(4.0 / self.y_scale);
        let maximum = (4000.0 / self.x_scale).min(4000.0 / self.y_scale);
        let factor = factor.clamp(minimum, maximum);
        self.x_scale *= factor;
        self.y_scale *= factor;
        self.center.x = before.x - (anchor.x - width / 2.0) / self.x_scale;
        self.center.y = before.y + (anchor.y - height / 2.0) / self.y_scale;
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

pub struct DesktopState {
    pub construction: Construction,
    pub camera: Camera,
    pub selected: Option<ObjectId>,
    pub error: Option<String>,
    pub hidden: HashSet<ObjectId>,
    pub appearance_revision: u64,
    pub show_axes: bool,
    pub show_grid: bool,
}

fn describe_error(error: &ConstructionError) -> String {
    match error {
        ConstructionError::UnknownReference(name) => format!("Unknown reference: {name}"),
        ConstructionError::DuplicateLabel(name) => format!("Name already in use: {name}"),
        ConstructionError::InvalidLabel(name) => format!("Invalid name: {name}"),
        ConstructionError::CircularDependency(_) => "Circular function dependency".into(),
        ConstructionError::HasDependents(_) => "Delete dependent functions first".into(),
        ConstructionError::InvalidExpression(error) => format!("Invalid expression: {error:?}"),
        ConstructionError::InvalidOperation(message) => (*message).into(),
        ConstructionError::NonFinite => "A value is not finite".into(),
        _ => format!("Construction error: {error:?}"),
    }
}

impl DesktopState {
    pub fn empty() -> Self {
        Self {
            construction: Construction::new(),
            camera: Camera::default(),
            selected: None,
            error: None,
            hidden: HashSet::new(),
            appearance_revision: 0,
            show_axes: true,
            show_grid: true,
        }
    }

    pub fn with_examples() -> Self {
        let mut state = Self::empty();
        for definition in ["f(x) = x^2", "g(x) = sin(x)"] {
            let _ = state.submit(definition);
        }
        state.selected = None;
        state
    }

    pub fn submit(&mut self, text: &str) -> Result<ObjectId, String> {
        if text.trim().is_empty() {
            let message = "Enter a function definition such as f(x) = x^2".to_string();
            self.error = Some(message.clone());
            return Err(message);
        }
        let geometry_command = text.split_once('=').is_some_and(|(_, body)| {
            [
                "Point(",
                "Segment(",
                "Line(",
                "Ray(",
                "Circle(",
                "Polygon(",
                "Intersect(",
            ]
            .iter()
            .any(|name| body.trim_start().starts_with(name))
        });
        if !geometry_command
            && let Some((_, source)) = text.split_once('=')
            && let Err(error) = geogebrax_core::expression::parse(source.trim())
        {
            let message = format!("Invalid expression: {error:?}");
            self.error = Some(message.clone());
            return Err(message);
        }
        let id = match if geometry_command {
            geogebrax_core::commands::execute(&mut self.construction, text)
        } else {
            self.construction.define_function(text)
        } {
            Ok(id) => id,
            Err(error) => {
                let message = describe_error(&error);
                self.error = Some(message.clone());
                return Err(message);
            }
        };
        match &self.construction.get(id).unwrap().status {
            ObjectStatus::Valid(_) => {
                self.selected = Some(id);
                self.error = None;
                Ok(id)
            }
            status => {
                let message = format!("Undefined object: {status:?}");
                self.error = Some(message.clone());
                Err(message)
            }
        }
    }

    pub fn delete_selected(&mut self) -> Result<(), String> {
        let id = self
            .selected
            .ok_or_else(|| "Select an object to delete".to_string())?;
        self.construction.delete(id).map_err(|error| {
            let message = describe_error(&error);
            self.error = Some(message.clone());
            message
        })?;
        self.selected = None;
        self.hidden.remove(&id);
        self.appearance_revision += 1;
        self.error = None;
        Ok(())
    }

    pub fn is_visible(&self, id: ObjectId) -> bool {
        !self.hidden.contains(&id)
    }

    pub fn toggle_visibility(&mut self, id: ObjectId) -> Result<(), String> {
        if self.construction.get(id).is_none() {
            return Err("Object no longer exists".into());
        }
        if !self.hidden.insert(id) {
            self.hidden.remove(&id);
        }
        self.appearance_revision += 1;
        Ok(())
    }

    pub fn toggle_axes(&mut self) {
        self.show_axes = !self.show_axes;
        self.appearance_revision += 1;
    }

    pub fn toggle_grid(&mut self) {
        self.show_grid = !self.show_grid;
        self.appearance_revision += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_roundtrip_pan_zoom_and_independent_scales() {
        let mut camera = Camera {
            x_scale: 40.0,
            y_scale: 80.0,
            ..Camera::default()
        };
        let world = Point2 { x: -2.0, y: 3.0 };
        let screen = camera.world_to_screen(world, 800.0, 600.0);
        assert_eq!(screen, Point2 { x: 320.0, y: 60.0 });
        assert_eq!(camera.screen_to_world(screen, 800.0, 600.0), world);
        let anchor = Point2 { x: 200.0, y: 150.0 };
        let before = camera.screen_to_world(anchor, 800.0, 600.0);
        camera.zoom_at(1.5, anchor, 800.0, 600.0);
        let after = camera.screen_to_world(anchor, 800.0, 600.0);
        assert!((before.x - after.x).abs() < 1e-12);
        assert!((before.y - after.y).abs() < 1e-12);
        let old = camera.center;
        camera.pan(60.0, -120.0);
        assert_eq!(
            camera.center,
            Point2 {
                x: old.x - 1.0,
                y: old.y - 1.0
            }
        );
    }

    #[test]
    fn zoom_buttons_wheel_reset_and_bounds() {
        let mut camera = Camera::default();
        let initial = camera.bounds(800.0, 600.0);
        let center = Point2 { x: 400.0, y: 300.0 };
        let initial_ratio = camera.x_scale / camera.y_scale;
        camera.zoom_at(1.25, center, 800.0, 600.0);
        assert!(camera.bounds(800.0, 600.0).x_max < initial.x_max);
        camera.zoom_at(1.0 / 1.25, center, 800.0, 600.0);
        assert!((camera.x_scale - 72.0).abs() < 1e-10);
        let wheel_factor = (100.0_f64 * 0.0015).exp();
        let mut wheel = camera;
        let mut button = camera;
        wheel.zoom_at(wheel_factor, center, 800.0, 600.0);
        button.zoom_at(wheel_factor, center, 800.0, 600.0);
        assert_eq!(wheel, button);
        for _ in 0..100 {
            button.zoom_at(1.25, center, 800.0, 600.0);
        }
        assert_eq!(button.x_scale / button.y_scale, initial_ratio);
        let mut independent = Camera {
            x_scale: 40.0,
            y_scale: 80.0,
            ..Camera::default()
        };
        for _ in 0..100 {
            independent.zoom_at(1.25, center, 800.0, 600.0);
        }
        assert!((independent.x_scale / independent.y_scale - 0.5).abs() < 1e-12);
        let bounds = button.bounds(800.0, 600.0);
        assert!(bounds.x_min.is_finite() && bounds.x_min < bounds.x_max);
        assert!(bounds.y_min.is_finite() && bounds.y_min < bounds.y_max);
        button.pan(75.0, -30.0);
        button.reset();
        assert_eq!(button, Camera::default());
        assert_eq!(button.bounds(800.0, 600.0), initial);
        assert_eq!(
            button.world_to_screen(Point2 { x: 1.0, y: -1.0 }, 800.0, 600.0),
            Point2 { x: 472.0, y: 372.0 }
        );
    }

    #[test]
    fn submit_redefine_and_delete() {
        let mut state = DesktopState::empty();
        let id = state.submit("f(x) = x^2").unwrap();
        assert_eq!(state.construction.evaluate_function(id, 3.0), Ok(9.0));
        assert_eq!(state.submit("f(t) = 2*t+3"), Ok(id));
        assert_eq!(state.construction.evaluate_function(id, 3.0), Ok(9.0));
        assert_eq!(state.construction.function_parameter(id), Ok(Some("t")));
        assert!(state.submit("f(x) = (").is_err());
        assert_eq!(state.construction.evaluate_function(id, 3.0), Ok(9.0));
        assert!(state.submit("f(x) = missing(x)").is_err());
        assert_eq!(state.construction.evaluate_function(id, 3.0), Ok(9.0));
        state.delete_selected().unwrap();
        assert!(state.construction.get(id).is_none());
    }

    #[test]
    fn geometry_commands_share_state_with_functions() {
        let mut state = DesktopState::empty();
        let f = state.submit("f(x) = x^2").unwrap();
        let a = state.submit("A = Point(1, 2)").unwrap();
        let b = state.submit("B = Point(4, 3)").unwrap();
        let s = state.submit("s = Segment(A, B)").unwrap();
        assert_eq!(state.construction.dependencies(s).unwrap(), &[a, b]);
        assert_eq!(state.construction.evaluate_function(f, 3.0), Ok(9.0));
        assert_eq!(state.selected, Some(s));
        state.delete_selected().unwrap();
        assert!(state.construction.get(s).is_none());
        assert!(state.construction.get(a).is_some());
        assert!(state.submit("bad = Segment(A, unknown)").is_err());
        assert!(state.construction.by_label("bad").is_none());
    }

    #[test]
    fn visibility_preserves_identity_dependencies_and_revision() {
        let mut state = DesktopState::empty();
        let a = state.submit("A = Point(1, 2)").unwrap();
        let b = state.submit("B = Point(4, 3)").unwrap();
        let segment = state.submit("s = Segment(A, B)").unwrap();
        let construction_revision = state.construction.revision();
        let appearance_revision = state.appearance_revision;
        assert!(state.is_visible(a));
        state.toggle_visibility(a).unwrap();
        assert!(!state.is_visible(a));
        assert!(state.is_visible(segment));
        assert_eq!(state.construction.dependencies(segment).unwrap(), &[a, b]);
        assert_eq!(state.construction.revision(), construction_revision);
        assert_eq!(state.appearance_revision, appearance_revision + 1);
        state.toggle_visibility(a).unwrap();
        assert!(state.is_visible(a));
        assert!(state.toggle_visibility(ObjectId(u64::MAX)).is_err());
        assert_eq!(state.appearance_revision, appearance_revision + 2);
        state.selected = Some(a);
        assert!(state.delete_selected().is_err());
        state.selected = Some(segment);
        state.delete_selected().unwrap();
        state.selected = Some(a);
        state.delete_selected().unwrap();
        assert!(!state.hidden.contains(&a));
    }

    #[test]
    fn graphics_options_change_only_appearance() {
        let mut state = DesktopState::with_examples();
        let revision = state.construction.revision();
        state.toggle_axes();
        state.toggle_grid();
        assert!(!state.show_axes && !state.show_grid);
        assert_eq!(state.construction.revision(), revision);
        assert_eq!(state.appearance_revision, 2);
    }
}
