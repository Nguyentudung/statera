use geogebrax_core::expression::{Error, parse};
use geogebrax_core::viewport::{Point2, Viewport2D};
use std::collections::HashMap;

#[test]
fn example_functions_evaluate_at_representative_points() {
    for (input, x, expected) in [
        ("x^2", 3.0, 9.0),
        ("sin(x)", 0.0, 0.0),
        ("cos(x)", 0.0, 1.0),
        ("2x + 3", 4.0, 11.0),
        ("sqrt(x)", 9.0, 3.0),
        ("log(x)", 100.0, 2.0),
    ] {
        let actual = parse(input)
            .unwrap()
            .evaluate(&HashMap::from([("x".to_string(), x)]))
            .unwrap();
        assert!((actual - expected).abs() < 1e-12, "{input}: {actual}");
    }
}

#[test]
fn viewport_and_domain_boundary() {
    let view = Viewport2D::new(Point2 { x: 640.0, y: 360.0 }, 80.0).unwrap();
    let world = view.screen_to_world(Point2 { x: 720.0, y: 280.0 }).unwrap();
    assert_eq!(world, Point2 { x: 1.0, y: 1.0 });
    let value = parse("sqrt(x)")
        .unwrap()
        .evaluate(&HashMap::from([("x".into(), world.x)]));
    assert_eq!(value, Ok(1.0));
    assert_eq!(
        parse("sqrt(-1)").unwrap().evaluate(&HashMap::new()),
        Err(Error::Domain)
    );
}
