//! Adaptive 2D function sampling. Output points remain in world coordinates.

use crate::construction::{Construction, MathType, ObjectId, ObjectStatus};
use crate::viewport::{Point2, Viewport2D, ViewportError};

/// Visible mathematical rectangle. Screen dimensions remain in `SamplingConfig`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GraphBounds {
    pub x_min: f64,
    pub x_max: f64,
    pub y_min: f64,
    pub y_max: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct SamplingConfig {
    pub width_px: u32,
    pub height_px: u32,
    /// Maximum midpoint deviation from the chord, measured in pixels.
    pub tolerance_px: f64,
    /// Width of initial sampling intervals before adaptive subdivision.
    pub base_step_px: f64,
    pub max_depth: u8,
    pub max_evaluations: usize,
    /// Optional inclusive restriction in world X coordinates.
    pub domain: Option<(f64, f64)>,
}

impl Default for SamplingConfig {
    fn default() -> Self {
        Self {
            width_px: 800,
            height_px: 600,
            tolerance_px: 0.75,
            base_step_px: 6.0,
            max_depth: 14,
            max_evaluations: 100_000,
            domain: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum SampleError {
    InvalidConfig,
    Viewport(ViewportError),
    MissingFunction(ObjectId),
    WrongType(ObjectId),
    Unavailable(ObjectStatus),
}

#[derive(Debug, Clone, PartialEq)]
pub struct CurveSegment {
    pub points: Vec<Point2>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SampledCurve {
    pub segments: Vec<CurveSegment>,
    pub evaluations: usize,
    /// True when the evaluation budget ended before the viewport was covered.
    pub truncated: bool,
}

struct Sampler<'a> {
    construction: &'a Construction,
    function: ObjectId,
    y_pixels_per_unit: f64,
    config: SamplingConfig,
    curve: SampledCurve,
    current: Vec<Point2>,
}

impl<'a> Sampler<'a> {
    fn sample(&mut self, x: f64) -> Option<Point2> {
        if self.curve.evaluations >= self.config.max_evaluations {
            self.curve.truncated = true;
            return None;
        }
        self.curve.evaluations += 1;
        self.construction
            .evaluate_function(self.function, x)
            .ok()
            .map(|y| Point2 { x, y })
    }

    fn flush(&mut self) {
        if self.current.len() >= 2 {
            self.curve.segments.push(CurveSegment {
                points: std::mem::take(&mut self.current),
            });
        } else {
            self.current.clear();
        }
    }

    fn emit(&mut self, a: Point2, b: Point2) {
        if self.current.last().is_none_or(|last| last.x != a.x) {
            self.current.push(a);
        }
        self.current.push(b);
    }

    fn refine(&mut self, ax: f64, a: Option<Point2>, bx: f64, b: Option<Point2>, depth: u8) {
        if self.curve.truncated {
            self.flush();
            return;
        }
        let mx = ax + (bx - ax) / 2.0;
        if mx <= ax || mx >= bx {
            self.flush();
            return;
        }
        let m = self.sample(mx);
        if a.is_none() && m.is_none() && b.is_none() {
            if depth >= self.config.max_depth || self.curve.truncated {
                self.flush();
                return;
            }
            let q1 = self.sample(ax + (bx - ax) / 4.0);
            let q3 = self.sample(ax + (bx - ax) * 0.75);
            if q1.is_none() && q3.is_none() {
                self.flush();
                return;
            }
        }
        if let (Some(a), Some(m), Some(b)) = (a, m, b) {
            let error_px = ((a.y / 2.0 + b.y / 2.0) - m.y).abs() * self.y_pixels_per_unit;
            if error_px.is_finite() && error_px <= self.config.tolerance_px {
                self.emit(a, b);
                return;
            }
        }
        if depth >= self.config.max_depth || self.curve.truncated {
            self.flush();
            return;
        }
        self.refine(ax, a, mx, m, depth + 1);
        self.refine(mx, m, bx, b, depth + 1);
    }
}

/// Sample one defined function over the visible X range; no GPUI or drawing API is used.
pub fn sample_function(
    construction: &Construction,
    function: ObjectId,
    viewport: Viewport2D,
    config: SamplingConfig,
) -> Result<SampledCurve, SampleError> {
    let top_left = viewport
        .screen_to_world(Point2 { x: 0.0, y: 0.0 })
        .map_err(SampleError::Viewport)?;
    let bottom_right = viewport
        .screen_to_world(Point2 {
            x: f64::from(config.width_px),
            y: f64::from(config.height_px),
        })
        .map_err(SampleError::Viewport)?;
    sample_function_in_bounds(
        construction,
        function,
        GraphBounds {
            x_min: top_left.x,
            x_max: bottom_right.x,
            y_min: bottom_right.y,
            y_max: top_left.y,
        },
        config,
    )
}

/// Sample over explicit world-space bounds with independent X and Y scales.
pub fn sample_function_in_bounds(
    construction: &Construction,
    function: ObjectId,
    bounds: GraphBounds,
    config: SamplingConfig,
) -> Result<SampledCurve, SampleError> {
    if config.width_px == 0
        || config.height_px == 0
        || config.max_evaluations == 0
        || config.max_depth == 0
        || !config.tolerance_px.is_finite()
        || config.tolerance_px <= 0.0
        || !config.base_step_px.is_finite()
        || config.base_step_px <= 0.0
        || config
            .domain
            .is_some_and(|(lo, hi)| !lo.is_finite() || !hi.is_finite() || lo > hi)
        || !bounds.x_min.is_finite()
        || !bounds.x_max.is_finite()
        || !bounds.y_min.is_finite()
        || !bounds.y_max.is_finite()
        || bounds.x_min >= bounds.x_max
        || bounds.y_min >= bounds.y_max
    {
        return Err(SampleError::InvalidConfig);
    }
    let obj = construction
        .get(function)
        .ok_or(SampleError::MissingFunction(function))?;
    if obj.kind != MathType::Function1 {
        return Err(SampleError::WrongType(function));
    }
    if !matches!(obj.status, ObjectStatus::Valid(_)) {
        return Err(SampleError::Unavailable(obj.status.clone()));
    }
    let x_range = bounds.x_max - bounds.x_min;
    let y_range = bounds.y_max - bounds.y_min;
    let x_pixels_per_unit = f64::from(config.width_px) / x_range;
    let y_pixels_per_unit = f64::from(config.height_px) / y_range;
    if !x_pixels_per_unit.is_finite()
        || !y_pixels_per_unit.is_finite()
        || x_pixels_per_unit <= 0.0
        || y_pixels_per_unit <= 0.0
    {
        return Err(SampleError::InvalidConfig);
    }
    let (mut left, mut right) = (bounds.x_min, bounds.x_max);
    if let Some((lo, hi)) = config.domain {
        left = left.max(lo);
        right = right.min(hi);
    }
    let mut sampler = Sampler {
        construction,
        function,
        y_pixels_per_unit,
        config,
        curve: SampledCurve {
            segments: Vec::new(),
            evaluations: 0,
            truncated: false,
        },
        current: Vec::new(),
    };
    if left >= right {
        return Ok(sampler.curve);
    }
    let width_px = (right - left) * x_pixels_per_unit;
    if !width_px.is_finite() {
        return Err(SampleError::InvalidConfig);
    }
    let count = (width_px / config.base_step_px).ceil().max(1.0) as usize;
    let count = count.min(config.max_evaluations);
    let step = (right - left) / count as f64;
    let mut ax = left;
    let mut a = sampler.sample(ax);
    for i in 1..=count {
        if sampler.curve.truncated {
            break;
        }
        let bx = if i == count {
            right
        } else {
            left + step * i as f64
        };
        let b = sampler.sample(bx);
        sampler.refine(ax, a, bx, b, 0);
        ax = bx;
        a = b;
    }
    sampler.flush();
    Ok(sampler.curve)
}
