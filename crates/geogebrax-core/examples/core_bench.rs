//! Run with `cargo run --release -p geogebrax-core --example core_bench`.
use geogebrax_core::expression::parse;
use geogebrax_core::viewport::{Point2, Viewport2D};
use std::collections::HashMap;
use std::hint::black_box;
use std::time::Instant;

fn main() {
    const N: usize = 1_000_000;
    let expr = parse("sin(x)+x^2").unwrap();
    let mut vars = HashMap::from([("x".to_string(), 0.0)]);
    let start = Instant::now();
    for i in 0..N {
        *vars.get_mut("x").unwrap() = i as f64 / 1000.0;
        black_box(expr.evaluate(black_box(&vars)).unwrap());
    }
    println!(
        "expression: {:.1} ns/eval",
        start.elapsed().as_nanos() as f64 / N as f64
    );

    let view = Viewport2D::new(Point2 { x: 640.0, y: 360.0 }, 80.0).unwrap();
    let start = Instant::now();
    for i in 0..N {
        black_box(
            view.world_to_screen(black_box(Point2 {
                x: i as f64,
                y: 1.0,
            }))
            .unwrap(),
        );
    }
    println!(
        "transform: {:.1} ns/point",
        start.elapsed().as_nanos() as f64 / N as f64
    );
}
