//! Run with `cargo run --release -p geogebrax-core --example construction_bench`.
use geogebrax_core::construction::Construction;
use std::time::Instant;

fn main() {
    const DEPTH: usize = 500;
    const UPDATES: usize = 100;
    let mut c = Construction::new();
    let root = c.add_scalar("a", 0.0).unwrap();
    let mut prior = "a".to_owned();
    for i in 0..DEPTH {
        let label = format!("d{i}");
        c.add_scalar_expr(&label, &format!("{prior}+1")).unwrap();
        prior = label;
    }
    let unrelated = c.add_scalar("u", 1.0).unwrap();
    let mut prior = "u".to_owned();
    for i in 0..DEPTH {
        let label = format!("z{i}");
        c.add_scalar_expr(&label, &format!("{prior}+1")).unwrap();
        prior = label;
    }
    let unrelated_tip = c.by_label(&prior).unwrap().id;
    let before = c.evaluation_count(unrelated_tip).unwrap();
    let start = Instant::now();
    for i in 0..UPDATES {
        c.set_scalar(root, i as f64).unwrap();
    }
    let elapsed = start.elapsed();
    assert_eq!(c.evaluation_count(unrelated).unwrap(), 1);
    assert_eq!(c.evaluation_count(unrelated_tip).unwrap(), before);
    assert_eq!(c.last_evaluation_order().len(), DEPTH + 1);
    println!(
        "{DEPTH} affected nodes, {DEPTH} unrelated nodes: {:.3} ms/update",
        elapsed.as_secs_f64() * 1000.0 / UPDATES as f64
    );
}
