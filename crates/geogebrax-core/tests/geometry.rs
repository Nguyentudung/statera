use geogebrax_core::commands;
use geogebrax_core::construction::{Construction, MathValue, ObjectStatus, UndefinedReason};
use geogebrax_core::geometry::{self, Circle2, GeometryError, Line2};
use geogebrax_core::viewport::Point2;

fn p(x: f64, y: f64) -> Point2 {
    Point2 { x, y }
}

#[test]
fn commands_bind_geometry_to_existing_registry_and_update_incrementally() {
    let mut c = Construction::new();
    let a = commands::execute(&mut c, "A = Point(1, 2)").unwrap();
    let b = commands::execute(&mut c, "B = Point(4, 2)").unwrap();
    let s = commands::execute(&mut c, "s = Segment(A, B)").unwrap();
    let l = commands::execute(&mut c, "l = Line(A, B)").unwrap();
    let r = commands::execute(&mut c, "r = Ray(A, B)").unwrap();
    let circle = commands::execute(&mut c, "c = Circle(A, B)").unwrap();
    let unrelated = commands::execute(&mut c, "U = Point(100, 100)").unwrap();
    assert_eq!(c.dependencies(s).unwrap(), &[a, b]);
    assert!(matches!(
        c.get(s).unwrap().status,
        ObjectStatus::Valid(MathValue::Segment2(_, _))
    ));
    assert!(matches!(
        c.get(l).unwrap().status,
        ObjectStatus::Valid(MathValue::Line2(_))
    ));
    assert!(matches!(
        c.get(r).unwrap().status,
        ObjectStatus::Valid(MathValue::Ray2(_))
    ));
    assert!(matches!(
        c.get(circle).unwrap().status,
        ObjectStatus::Valid(MathValue::Circle2(_))
    ));
    let before = c.evaluation_count(unrelated).unwrap();
    c.set_point(a, p(1.0, 3.0)).unwrap();
    assert_eq!(c.evaluation_count(unrelated).unwrap(), before);
    assert_eq!(c.last_evaluation_order(), &[a, s, l, r, circle]);
    assert!(c.delete(a).is_err());
    let removed = c.delete_cascade(a).unwrap();
    assert!(removed.contains(&s) && removed.contains(&circle));
    assert!(c.get(b).is_some() && c.get(unrelated).is_some());
}

#[test]
fn circle_polygon_and_intersections() {
    let mut c = Construction::new();
    let a = commands::execute(&mut c, "A = Point(0, 0)").unwrap();
    let b = commands::execute(&mut c, "B = Point(4, 0)").unwrap();
    let _d = commands::execute(&mut c, "D = Point(0, 3)").unwrap();
    let poly = commands::execute(&mut c, "poly = Polygon(A, B, D)").unwrap();
    match &c.get(poly).unwrap().status {
        ObjectStatus::Valid(MathValue::Polygon2(value)) => {
            assert_eq!(value.area, 6.0);
            assert_eq!(value.perimeter, 12.0);
        }
        other => panic!("{other:?}"),
    }
    let circle = commands::execute(&mut c, "c = Circle(A, 2)").unwrap();
    let line = commands::execute(&mut c, "l = Line(A, B)").unwrap();
    let intersections = commands::execute(&mut c, "i = Intersect(l, c)").unwrap();
    assert!(matches!(&c.get(intersections).unwrap().status,
        ObjectStatus::Valid(MathValue::Intersections2(points)) if points.len() == 2));
    c.set_point(b, p(0.0, 0.0)).unwrap();
    assert!(matches!(
        c.get(line).unwrap().status,
        ObjectStatus::Undefined(UndefinedReason::Geometry(GeometryError::Degenerate))
    ));
    assert!(matches!(
        c.get(intersections).unwrap().status,
        ObjectStatus::Undefined(_)
    ));
    assert!(matches!(
        c.get(poly).unwrap().status,
        ObjectStatus::Undefined(_)
    ));
    c.set_point(b, p(4.0, 0.0)).unwrap();
    assert!(matches!(
        c.get(poly).unwrap().status,
        ObjectStatus::Valid(_)
    ));
    assert!(matches!(
        c.get(circle).unwrap().status,
        ObjectStatus::Valid(_)
    ));
    assert!(c.get(a).is_some());
}

#[test]
fn invalid_commands_do_not_change_construction() {
    let mut c = Construction::new();
    let a = commands::execute(&mut c, "A = Point(1, 2)").unwrap();
    let rev = c.revision();
    assert!(commands::execute(&mut c, "s = Segment(A, missing)").is_err());
    assert!(commands::execute(&mut c, "s = Segment(A, A)").is_ok());
    assert!(matches!(
        c.by_label("s").unwrap().status,
        ObjectStatus::Undefined(_)
    ));
    assert!(commands::execute(&mut c, "q = Circle(A, -1)").is_ok());
    assert!(matches!(
        c.by_label("q").unwrap().status,
        ObjectStatus::Undefined(_)
    ));
    assert!(c.get(a).is_some());
    assert!(rev < c.revision());
    let current = c.revision();
    assert!(commands::execute(&mut c, "poly = Polygon(A, q, A)").is_err());
    assert_eq!(c.revision(), current);
    assert!(c.by_label("poly").is_none());
}

#[test]
fn analytic_intersection_cases() {
    assert_eq!(geometry::distance(p(0.0, 0.0), p(3.0, 4.0)), Ok(5.0));
    let horizontal = Line2::through(p(-2.0, 0.0), p(2.0, 0.0)).unwrap();
    let vertical = Line2::through(p(0.0, -2.0), p(0.0, 2.0)).unwrap();
    assert_eq!(geometry::line_line(horizontal, vertical), vec![p(0.0, 0.0)]);
    let circle = Circle2::new(p(0.0, 0.0), 1.0).unwrap();
    assert_eq!(
        geometry::line_circle(horizontal, circle),
        vec![p(-1.0, 0.0), p(1.0, 0.0)]
    );
    assert_eq!(
        geometry::circle_circle(circle, Circle2::new(p(2.0, 0.0), 1.0).unwrap()),
        vec![p(1.0, 0.0)]
    );
    assert!(geometry::circle_circle(circle, Circle2::new(p(5.0, 0.0), 1.0).unwrap()).is_empty());
    assert_eq!(
        Circle2::through_three(p(1.0, 0.0), p(0.0, 1.0), p(-1.0, 0.0)).unwrap(),
        circle
    );
    assert_eq!(
        Circle2::through_three(p(0.0, 0.0), p(1.0, 0.0), p(2.0, 0.0)),
        Err(GeometryError::Degenerate)
    );
}

#[test]
fn coincident_objects_are_undefined_instead_of_zero_intersections() {
    let mut c = Construction::new();
    commands::execute(&mut c, "A = Point(0, 0)").unwrap();
    commands::execute(&mut c, "B = Point(1, 0)").unwrap();
    commands::execute(&mut c, "l = Line(A, B)").unwrap();
    commands::execute(&mut c, "m = Line(A, B)").unwrap();
    let id = commands::execute(&mut c, "i = Intersect(l, m)").unwrap();
    assert!(matches!(
        c.get(id).unwrap().status,
        ObjectStatus::Undefined(UndefinedReason::Geometry(
            GeometryError::InfiniteIntersections
        ))
    ));
}
