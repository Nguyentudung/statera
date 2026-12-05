//! A Cartesian viewport with screen coordinates increasing downward.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point2 {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ViewportError {
    NonFinite,
    InvalidScale,
}

/// `origin` is the screen position of world (0, 0); scale is pixels per unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewport2D {
    origin: Point2,
    scale: f64,
}

impl Viewport2D {
    pub fn new(origin: Point2, scale: f64) -> Result<Self, ViewportError> {
        if !origin.x.is_finite() || !origin.y.is_finite() || !scale.is_finite() {
            return Err(ViewportError::NonFinite);
        }
        if scale <= 0.0 {
            return Err(ViewportError::InvalidScale);
        }
        Ok(Self { origin, scale })
    }

    pub fn origin(self) -> Point2 {
        self.origin
    }
    pub fn scale(self) -> f64 {
        self.scale
    }

    pub fn world_to_screen(self, p: Point2) -> Result<Point2, ViewportError> {
        Self::finite(Point2 {
            x: self.origin.x + p.x * self.scale,
            y: self.origin.y - p.y * self.scale,
        })
    }

    pub fn screen_to_world(self, p: Point2) -> Result<Point2, ViewportError> {
        Self::finite(Point2 {
            x: (p.x - self.origin.x) / self.scale,
            y: (self.origin.y - p.y) / self.scale,
        })
    }

    pub fn pan(&mut self, dx: f64, dy: f64) -> Result<(), ViewportError> {
        let next = Self::finite(Point2 {
            x: self.origin.x + dx,
            y: self.origin.y + dy,
        })?;
        self.origin = next;
        Ok(())
    }

    /// Changes scale while keeping the world point under `anchor` fixed.
    pub fn zoom_at(&mut self, factor: f64, anchor: Point2) -> Result<(), ViewportError> {
        if !factor.is_finite() || factor <= 0.0 {
            return Err(ViewportError::InvalidScale);
        }
        let world = self.screen_to_world(anchor)?;
        let scale = self.scale * factor;
        if !scale.is_finite() || scale <= 0.0 {
            return Err(ViewportError::InvalidScale);
        }
        let origin = Self::finite(Point2 {
            x: anchor.x - world.x * scale,
            y: anchor.y + world.y * scale,
        })?;
        self.scale = scale;
        self.origin = origin;
        Ok(())
    }

    fn finite(p: Point2) -> Result<Point2, ViewportError> {
        if p.x.is_finite() && p.y.is_finite() {
            Ok(p)
        } else {
            Err(ViewportError::NonFinite)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_pan_and_zoom_anchor() {
        let mut v = Viewport2D::new(Point2 { x: 400.0, y: 300.0 }, 50.0).unwrap();
        let world = Point2 { x: -2.5, y: 3.25 };
        let screen = v.world_to_screen(world).unwrap();
        assert_eq!(v.screen_to_world(screen).unwrap(), world);
        v.pan(25.0, -10.0).unwrap();
        let anchor = Point2 { x: 123.0, y: 234.0 };
        let before = v.screen_to_world(anchor).unwrap();
        v.zoom_at(1.5, anchor).unwrap();
        let after = v.screen_to_world(anchor).unwrap();
        assert!((before.x - after.x).abs() < 1e-12);
        assert!((before.y - after.y).abs() < 1e-12);
    }

    #[test]
    fn invalid_values_do_not_mutate_view() {
        let mut v = Viewport2D::new(Point2 { x: 0.0, y: 0.0 }, 1.0).unwrap();
        assert_eq!(
            v.zoom_at(f64::INFINITY, Point2 { x: 1.0, y: 1.0 }),
            Err(ViewportError::InvalidScale)
        );
        assert_eq!(v.pan(f64::NAN, 0.0), Err(ViewportError::NonFinite));
        assert_eq!(v.scale(), 1.0);
        assert_eq!(v.origin(), Point2 { x: 0.0, y: 0.0 });
    }
}
