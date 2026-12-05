//! Run with `cargo run --release -p geogebrax-core --example function_bench`.
use geogebrax_core::construction::{Construction, ObjectId};
use geogebrax_core::graph::{SamplingConfig, sample_function};
use geogebrax_core::viewport::{Point2, Viewport2D};
use std::hint::black_box;
use std::time::Instant;

fn eval_bench(c: &Construction, id: ObjectId, label: &str) {
    const N: usize = 500_000;
    for i in 0..1000 {
        black_box(c.evaluate_function(id, i as f64 / 1000.0).unwrap());
    }
    let start = Instant::now();
    for i in 0..N {
        black_box(
            c.evaluate_function(black_box(id), black_box(i as f64 / 1000.0))
                .unwrap(),
        );
    }
    println!(
        "{label}: {:.1} ns/evaluation",
        start.elapsed().as_nanos() as f64 / N as f64
    );
}

fn sample_bench(c: &Construction, id: ObjectId, label: &str, view: Viewport2D) {
    const N: usize = 200;
    let config = SamplingConfig::default();
    let _ = sample_function(c, id, view, config).unwrap();
    let start = Instant::now();
    let mut last = None;
    for _ in 0..N {
        last = Some(black_box(sample_function(c, id, view, config).unwrap()));
    }
    let last = last.unwrap();
    println!(
        "{label}: {:.1} us/sample, {} evaluations, {} segments",
        start.elapsed().as_micros() as f64 / N as f64,
        last.evaluations,
        last.segments.len()
    );
}

fn main() {
    let mut c = Construction::new();
    let simple = c.add_function("simple", "x", "2*x+3").unwrap();
    let nested = c.add_function("nested", "x", "simple(x)+sin(x)").unwrap();
    let complex = c
        .add_function("complex", "x", "sin(8*x^2)+cos(3*x)")
        .unwrap();
    let reciprocal = c.add_function("reciprocal", "x", "1/x").unwrap();
    let tangent = c.add_function("tangent", "x", "tan(x)").unwrap();
    let view = Viewport2D::new(Point2 { x: 400.0, y: 300.0 }, 80.0).unwrap();
    eval_bench(&c, simple, "simple function");
    eval_bench(&c, nested, "nested function");
    sample_bench(&c, simple, "simple sampling", view);
    sample_bench(&c, complex, "complex sampling", view);
    sample_bench(&c, reciprocal, "reciprocal sampling", view);
    sample_bench(&c, tangent, "tangent sampling", view);
}
