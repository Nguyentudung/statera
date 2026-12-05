//! Run with `cargo run --release -p geogebrax-core --example geometry_bench`.
use geogebrax_core::construction::{Construction, MathType};
use geogebrax_core::viewport::Point2;
use std::time::Instant;

fn main() {
    const DEPENDENTS: usize = 500;
    const UNRELATED: usize = 500;
    const UPDATES: usize = 100;
    let mut c = Construction::new();
    let root = c.add_point("A", Point2 { x: 0.0, y: 0.0 }).unwrap();
    let fixed = c.add_point("B", Point2 { x: 1.0, y: 2.0 }).unwrap();
    let unrelated = c.add_point("U", Point2 { x: 10.0, y: 10.0 }).unwrap();
    let start = Instant::now();
    for i in 0..DEPENDENTS {
        c.add_two_point_geometry(&format!("l{i}"), MathType::Line2, root, fixed)
            .unwrap();
    }
    let create_ms = start.elapsed().as_secs_f64() * 1000.0;
    for i in 0..UNRELATED {
        c.add_two_point_geometry(&format!("u{i}"), MathType::Line2, unrelated, fixed)
            .unwrap();
    }
    let untouched = c.by_label("u0").unwrap().id;
    let before = c.evaluation_count(untouched).unwrap();
    let start = Instant::now();
    for i in 0..UPDATES {
        c.set_point(
            root,
            Point2 {
                x: i as f64 / 10.0,
                y: 0.0,
            },
        )
        .unwrap();
    }
    let move_ms = start.elapsed().as_secs_f64() * 1000.0 / UPDATES as f64;
    assert_eq!(c.last_evaluation_order().len(), DEPENDENTS + 1);
    assert_eq!(c.evaluation_count(untouched).unwrap(), before);
    println!(
        "create {DEPENDENTS} dependent lines: {create_ms:.3} ms; move point with {DEPENDENTS} affected and {UNRELATED} unrelated lines: {move_ms:.3} ms/update"
    );
}
