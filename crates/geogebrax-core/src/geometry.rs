//! Finite Euclidean geometry values. No UI or construction ownership lives here.

use crate::viewport::Point2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line2 {
    pub origin: Point2,
    pub direction: Point2,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Circle2 {
    pub center: Point2,
    pub radius: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Polygon2 {
    pub vertices: Vec<Point2>,
    pub perimeter: f64,
    pub area: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeometryError {
    NonFinite,
    Degenerate,
    InvalidRadius,
    InfiniteIntersections,
}

fn finite(p: Point2) -> bool {
    p.x.is_finite() && p.y.is_finite()
}

fn sub(a: Point2, b: Point2) -> Point2 {
    Point2 {
        x: a.x - b.x,
        y: a.y - b.y,
    }
}

fn cross(a: Point2, b: Point2) -> f64 {
    a.x.mul_add(b.y, -a.y * b.x)
}

fn dot(a: Point2, b: Point2) -> f64 {
    a.x.mul_add(b.x, a.y * b.y)
}

pub fn distance(a: Point2, b: Point2) -> Result<f64, GeometryError> {
    if !finite(a) || !finite(b) {
        return Err(GeometryError::NonFinite);
    }
    let value = (a.x - b.x).hypot(a.y - b.y);
    if value.is_finite() {
        Ok(value)
    } else {
        Err(GeometryError::NonFinite)
    }
}

impl Line2 {
    pub fn through(a: Point2, b: Point2) -> Result<Self, GeometryError> {
        if !finite(a) || !finite(b) {
            return Err(GeometryError::NonFinite);
        }
        let d = sub(b, a);
        let length = d.x.hypot(d.y);
        if length == 0.0 {
            return Err(GeometryError::Degenerate);
        }
        if !length.is_finite() {
            return Err(GeometryError::NonFinite);
        }
        Ok(Self {
            origin: a,
            direction: Point2 {
                x: d.x / length,
                y: d.y / length,
            },
        })
    }

    pub fn point_at(self, t: f64) -> Point2 {
        Point2 {
            x: self.direction.x.mul_add(t, self.origin.x),
            y: self.direction.y.mul_add(t, self.origin.y),
        }
    }
}

impl Circle2 {
    pub fn new(center: Point2, radius: f64) -> Result<Self, GeometryError> {
        if !finite(center) || !radius.is_finite() {
            return Err(GeometryError::NonFinite);
        }
        if radius <= 0.0 {
            return Err(GeometryError::InvalidRadius);
        }
        Ok(Self { center, radius })
    }

    pub fn through(center: Point2, point: Point2) -> Result<Self, GeometryError> {
        if !finite(point) {
            return Err(GeometryError::NonFinite);
        }
        Self::new(center, (point.x - center.x).hypot(point.y - center.y))
    }

    pub fn through_three(a: Point2, b: Point2, c: Point2) -> Result<Self, GeometryError> {
        if !finite(a) || !finite(b) || !finite(c) {
            return Err(GeometryError::NonFinite);
        }
        let u = sub(b, a);
        let v = sub(c, a);
        let determinant = 2.0 * cross(u, v);
        let scale = u.x.hypot(u.y) * v.x.hypot(v.y);
        if determinant.abs() <= 1e-12 * scale {
            return Err(GeometryError::Degenerate);
        }
        let u2 = dot(u, u);
        let v2 = dot(v, v);
        let center = Point2 {
            x: a.x + (u2 * v.y - v2 * u.y) / determinant,
            y: a.y + (v2 * u.x - u2 * v.x) / determinant,
        };
        Self::through(center, a)
    }
}

impl Polygon2 {
    pub fn new(vertices: Vec<Point2>) -> Result<Self, GeometryError> {
        if vertices.len() < 3 {
            return Err(GeometryError::Degenerate);
        }
        if vertices.iter().any(|p| !finite(*p)) {
            return Err(GeometryError::NonFinite);
        }
        let mut perimeter = 0.0;
        let mut signed_area = 0.0;
        for (a, b) in vertices.iter().zip(vertices.iter().cycle().skip(1)) {
            perimeter += (b.x - a.x).hypot(b.y - a.y);
            signed_area += cross(*a, *b);
        }
        let area = signed_area.abs() / 2.0;
        if !perimeter.is_finite() || !area.is_finite() {
            return Err(GeometryError::NonFinite);
        }
        if area == 0.0 {
            return Err(GeometryError::Degenerate);
        }
        Ok(Self {
            vertices,
            perimeter,
            area,
        })
    }
}

pub fn line_line(a: Line2, b: Line2) -> Vec<Point2> {
    let det = cross(a.direction, b.direction);
    if det.abs() <= 1e-12 {
        return Vec::new();
    }
    let t = cross(sub(b.origin, a.origin), b.direction) / det;
    let p = a.point_at(t);
    if finite(p) { vec![p] } else { Vec::new() }
}

pub fn lines_coincident(a: Line2, b: Line2) -> bool {
    cross(a.direction, b.direction).abs() <= 1e-12
        && cross(sub(b.origin, a.origin), a.direction).abs() <= 1e-12
}

pub fn line_circle(line: Line2, circle: Circle2) -> Vec<Point2> {
    let offset = sub(circle.center, line.origin);
    let projection = dot(offset, line.direction);
    let closest = line.point_at(projection);
    let distance = (closest.x - circle.center.x).hypot(closest.y - circle.center.y);
    if distance > circle.radius {
        return Vec::new();
    }
    let delta = ((circle.radius - distance) * (circle.radius + distance)).sqrt();
    let a = line.point_at(projection - delta);
    let b = line.point_at(projection + delta);
    if !finite(a) || !finite(b) {
        return Vec::new();
    }
    if delta <= 1e-12 * circle.radius {
        vec![closest]
    } else {
        vec![a, b]
    }
}

pub fn circle_circle(a: Circle2, b: Circle2) -> Vec<Point2> {
    let dx = b.center.x - a.center.x;
    let dy = b.center.y - a.center.y;
    let d = dx.hypot(dy);
    if d == 0.0 || d > a.radius + b.radius || d < (a.radius - b.radius).abs() {
        return Vec::new();
    }
    let along = (a.radius * a.radius - b.radius * b.radius + d * d) / (2.0 * d);
    let height2 = (a.radius - along) * (a.radius + along);
    if height2 < -1e-10 * a.radius * a.radius {
        return Vec::new();
    }
    let height = height2.max(0.0).sqrt();
    let base = Point2 {
        x: a.center.x + along * dx / d,
        y: a.center.y + along * dy / d,
    };
    let offset = Point2 {
        x: -height * dy / d,
        y: height * dx / d,
    };
    let p = Point2 {
        x: base.x + offset.x,
        y: base.y + offset.y,
    };
    let q = Point2 {
        x: base.x - offset.x,
        y: base.y - offset.y,
    };
    if !finite(p) || !finite(q) {
        return Vec::new();
    }
    if height <= 1e-12 * a.radius.max(b.radius) {
        vec![base]
    } else {
        vec![p, q]
    }
}
