use geogebrax_core::construction::Construction;
use geogebrax_core::graph::{
    GraphBounds, SampleError, SamplingConfig, sample_function, sample_function_in_bounds,
};
use geogebrax_core::viewport::{Point2, Viewport2D};

fn view() -> Viewport2D {
    Viewport2D::new(Point2 { x: 400.0, y: 300.0 }, 80.0).unwrap()
}

#[test]
fn smooth_curves_are_accurate_and_adaptive() {
    let mut c = Construction::new();
    let linear = c.add_function("linear", "x", "x").unwrap();
    let quadratic = c.add_function("quadratic", "x", "x^2").unwrap();
    let config = SamplingConfig {
        base_step_px: 32.0,
        ..SamplingConfig::default()
    };
    let a = sample_function(&c, linear, view(), config).unwrap();
    let b = sample_function(&c, quadratic, view(), config).unwrap();
    assert_eq!(a.segments.len(), 1);
    assert_eq!(b.segments.len(), 1);
    assert!(b.segments[0].points.len() > a.segments[0].points.len());
    for pair in b.segments[0].points.windows(2) {
        let x = (pair[0].x + pair[1].x) / 2.0;
        let chord = (pair[0].y + pair[1].y) / 2.0;
        let error_px = (x * x - chord).abs() * view().scale();
        assert!(error_px <= config.tolerance_px + 1e-9, "error {error_px}");
    }
}

#[test]
fn reciprocal_and_tangent_do_not_bridge_asymptotes() {
    let mut c = Construction::new();
    let reciprocal = c.add_function("reciprocal", "x", "1/x").unwrap();
    let shifted = c.add_function("shifted", "x", "1/(x-0.13)").unwrap();
    let tangent = c.add_function("tangent", "x", "tan(x)").unwrap();
    let reciprocal_curve =
        sample_function(&c, reciprocal, view(), SamplingConfig::default()).unwrap();
    assert!(reciprocal_curve.segments.len() >= 2);
    for segment in &reciprocal_curve.segments {
        assert!(
            segment.points.iter().all(|p| p.x < 0.0) || segment.points.iter().all(|p| p.x > 0.0)
        );
    }
    let shifted_curve = sample_function(&c, shifted, view(), SamplingConfig::default()).unwrap();
    assert!(shifted_curve.segments.len() >= 2);
    for segment in &shifted_curve.segments {
        assert!(
            !segment
                .points
                .windows(2)
                .any(|pair| pair[0].x < 0.13 && pair[1].x > 0.13)
        );
    }
    let tan_curve = sample_function(&c, tangent, view(), SamplingConfig::default()).unwrap();
    let pole = std::f64::consts::FRAC_PI_2;
    assert!(tan_curve.segments.len() >= 2);
    for segment in &tan_curve.segments {
        assert!(
            !segment
                .points
                .windows(2)
                .any(|pair| pair[0].x < pole && pair[1].x > pole)
        );
    }
}

#[test]
fn undefined_domains_and_domain_restrictions_create_safe_segments() {
    let mut c = Construction::new();
    let sqrt = c.add_function("root", "x", "sqrt(x)").unwrap();
    let log = c.add_function("logarithm", "x", "log(x)").unwrap();
    for function in [sqrt, log] {
        let curve = sample_function(&c, function, view(), SamplingConfig::default()).unwrap();
        assert!(
            !curve.segments.is_empty(),
            "function {function:?}, evaluations {}",
            curve.evaluations
        );
        assert!(
            curve
                .segments
                .iter()
                .flat_map(|s| &s.points)
                .all(|p| p.x >= 0.0 && p.y.is_finite())
        );
    }
    let config = SamplingConfig {
        domain: Some((1.0, 2.0)),
        ..SamplingConfig::default()
    };
    let curve = sample_function(&c, sqrt, view(), config).unwrap();
    assert!(
        curve
            .segments
            .iter()
            .flat_map(|s| &s.points)
            .all(|p| p.x >= 1.0 && p.x <= 2.0)
    );
}

#[test]
fn sampling_budget_and_config_errors_are_explicit() {
    let mut c = Construction::new();
    let f = c.add_function("f", "x", "sin(x^2)").unwrap();
    let config = SamplingConfig {
        max_evaluations: 20,
        ..SamplingConfig::default()
    };
    let curve = sample_function(&c, f, view(), config).unwrap();
    assert!(curve.truncated);
    assert_eq!(curve.evaluations, 20);
    assert_eq!(
        sample_function(
            &c,
            f,
            view(),
            SamplingConfig {
                width_px: 0,
                ..SamplingConfig::default()
            }
        ),
        Err(SampleError::InvalidConfig)
    );
}

#[test]
fn changing_captured_scalar_changes_sampled_curve() {
    let mut c = Construction::new();
    let a = c.add_scalar("a", 2.0).unwrap();
    let f = c.add_function("f", "x", "a*x").unwrap();
    let before = sample_function(&c, f, view(), SamplingConfig::default()).unwrap();
    c.set_scalar(a, 4.0).unwrap();
    let after = sample_function(&c, f, view(), SamplingConfig::default()).unwrap();
    assert_eq!(before.segments.len(), 1);
    assert_eq!(after.segments.len(), 1);
    assert_eq!(
        before.segments[0].points[0].x,
        after.segments[0].points[0].x
    );
    assert_eq!(
        after.segments[0].points[0].y,
        2.0 * before.segments[0].points[0].y
    );
}

#[test]
fn explicit_mathematical_bounds_use_independent_axis_scales() {
    let mut c = Construction::new();
    let f = c.add_function("f", "x", "x^2").unwrap();
    let bounds = GraphBounds {
        x_min: -2.0,
        x_max: 2.0,
        y_min: -1.0,
        y_max: 9.0,
    };
    let config = SamplingConfig {
        width_px: 1000,
        height_px: 500,
        base_step_px: 32.0,
        ..SamplingConfig::default()
    };
    let curve = sample_function_in_bounds(&c, f, bounds, config).unwrap();
    assert_eq!(curve.segments.len(), 1);
    let points = &curve.segments[0].points;
    assert_eq!(points.first().unwrap().x, -2.0);
    assert_eq!(points.last().unwrap().x, 2.0);
    for pair in points.windows(2) {
        let x = (pair[0].x + pair[1].x) / 2.0;
        let chord = (pair[0].y + pair[1].y) / 2.0;
        assert!((x * x - chord).abs() * 50.0 <= config.tolerance_px + 1e-9);
    }
    assert_eq!(
        sample_function_in_bounds(
            &c,
            f,
            GraphBounds {
                x_max: -2.0,
                ..bounds
            },
            config
        ),
        Err(SampleError::InvalidConfig)
    );
    assert_eq!(
        sample_function_in_bounds(
            &c,
            f,
            GraphBounds {
                y_min: f64::NAN,
                ..bounds
            },
            config
        ),
        Err(SampleError::InvalidConfig)
    );
}

#[test]
fn quarter_probes_find_a_defined_island() {
    let mut c = Construction::new();
    let f = c.add_function("f", "x", "sqrt(0.01-(x-0.25)^2)").unwrap();
    let bounds = GraphBounds {
        x_min: 0.0,
        x_max: 1.0,
        y_min: -1.0,
        y_max: 1.0,
    };
    let config = SamplingConfig {
        base_step_px: 800.0,
        ..SamplingConfig::default()
    };
    let curve = sample_function_in_bounds(&c, f, bounds, config).unwrap();
    assert!(!curve.segments.is_empty());
    assert!(
        curve
            .segments
            .iter()
            .flat_map(|s| &s.points)
            .all(|p| p.x >= 0.15 && p.x <= 0.35)
    );
}
