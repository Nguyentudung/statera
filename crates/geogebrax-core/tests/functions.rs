use geogebrax_core::construction::{
    Construction, ConstructionError, MathType, MathValue, ObjectStatus, UndefinedReason,
};
use geogebrax_core::expression::{Error, parse};

fn scalar(c: &Construction, name: &str) -> f64 {
    match &c.by_label(name).unwrap().status {
        ObjectStatus::Valid(MathValue::Scalar(n)) => *n,
        other => panic!("{name} was {other:?}"),
    }
}

#[test]
fn functions_capture_scalars_and_call_other_functions() {
    let mut c = Construction::new();
    let a = c.add_scalar("a", 2.0).unwrap();
    let f = c.add_function("f", "x", "a*x^2").unwrap();
    let g = c.add_function("g", "x", "f(x)+sin(pi/2)").unwrap();
    let h = c.add_function("h", "t", "g(t)+3").unwrap();
    let result = c.add_scalar_expr("result", "h(3)").unwrap();
    assert_eq!(c.get(f).unwrap().kind, MathType::Function1);
    assert_eq!(c.dependencies(f).unwrap(), &[a]);
    assert_eq!(c.dependencies(g).unwrap(), &[f]);
    assert_eq!(c.dependencies(h).unwrap(), &[g]);
    assert_eq!(c.dependencies(result).unwrap(), &[h]);
    assert_eq!(c.evaluate_function(h, 3.0), Ok(22.0));
    assert_eq!(scalar(&c, "result"), 22.0);
    c.rename(f, "renamed").unwrap();
    c.set_scalar(a, 4.0).unwrap();
    assert_eq!(c.last_evaluation_order(), &[a, f, g, h, result]);
    assert_eq!(scalar(&c, "result"), 40.0);
    assert_eq!(c.evaluate_function(g, 2.0), Ok(17.0));
}

#[test]
fn redefinition_preserves_identity_and_rewires_dependencies() {
    let mut c = Construction::new();
    let a = c.add_scalar("a", 2.0).unwrap();
    let b = c.add_scalar("b", 10.0).unwrap();
    let f = c.add_function("f", "x", "a*x").unwrap();
    let g = c.add_function("g", "x", "f(x)+1").unwrap();
    c.redefine_function(f, "t", "b*t+2").unwrap();
    assert_eq!(c.by_label("f").unwrap().id, f);
    assert_eq!(c.dependencies(f).unwrap(), &[b]);
    assert_eq!(c.evaluate_function(g, 3.0), Ok(33.0));
    let count = c.evaluation_count(g).unwrap();
    c.set_scalar(a, 5.0).unwrap();
    assert_eq!(c.evaluation_count(g).unwrap(), count);
    c.set_scalar(b, 2.0).unwrap();
    assert_eq!(c.evaluate_function(g, 3.0), Ok(9.0));
    assert_eq!(c.evaluation_count(g).unwrap(), count + 1);
    let revision = c.revision();
    assert!(matches!(
        c.redefine_function(f, "x", "g(x)"),
        Err(ConstructionError::CircularDependency(_))
    ));
    assert_eq!(c.revision(), revision);
    assert_eq!(c.evaluate_function(g, 3.0), Ok(9.0));
}

#[test]
fn function_domains_and_invalid_definitions_are_explicit() {
    let mut c = Construction::new();
    let f = c.add_function("f", "x", "sqrt(x)+log(x)").unwrap();
    assert!((c.evaluate_function(f, 100.0).unwrap() - 12.0).abs() < 1e-12);
    assert_eq!(c.evaluate_function(f, -1.0), Err(Error::Domain));
    assert_eq!(c.evaluate_function(f, 0.0), Err(Error::NonFinite));
    assert_eq!(c.evaluate_function(f, f64::INFINITY), Err(Error::NonFinite));
    assert_eq!(c.evaluate_function(f, f64::NAN), Err(Error::Domain));
    let reciprocal = c.add_function("r", "x", "1/x").unwrap();
    assert_eq!(
        c.evaluate_function(reciprocal, 0.0),
        Err(Error::DivisionByZero)
    );
    assert_eq!(c.evaluate_function(reciprocal, 2.0), Ok(0.5));
    let dependent = c.add_function("dependent", "x", "r(x)+1").unwrap();
    c.redefine_function(reciprocal, "x", "1+").unwrap();
    assert!(matches!(
        c.get(reciprocal).unwrap().status,
        ObjectStatus::Invalid(_)
    ));
    assert_eq!(
        c.get(dependent).unwrap().status,
        ObjectStatus::Undefined(UndefinedReason::Upstream(reciprocal))
    );
    c.redefine_function(reciprocal, "x", "2*x").unwrap();
    assert_eq!(c.evaluate_function(dependent, 3.0), Ok(7.0));
}

#[test]
fn function_binding_errors_and_deletion_are_atomic() {
    let mut c = Construction::new();
    let a = c.add_scalar("a", 1.0).unwrap();
    assert!(matches!(
        c.add_function("self_call", "x", "self_call(x)"),
        Err(ConstructionError::CircularDependency(_))
    ));
    assert!(matches!(
        c.add_function("bad", "x", "a(x)"),
        Err(ConstructionError::WrongType { .. })
    ));
    assert_eq!(
        c.add_function("bad", "x", "missing(x)"),
        Err(ConstructionError::UnknownReference("missing".into()))
    );
    let f = c.add_function("f", "x", "a*x").unwrap();
    assert_eq!(c.delete(a), Err(ConstructionError::HasDependents(a)));
    assert_eq!(c.delete(f), Ok(()));
    assert_eq!(c.evaluate_function(f, 1.0), Err(Error::MissingObject(f.0)));
}

#[test]
fn parser_keeps_user_calls_distinct_from_implicit_multiplication() {
    assert_eq!(
        parse("foo(2)").unwrap().evaluate(&Default::default()),
        Err(Error::UnknownFunction("foo".into()))
    );
    let mut c = Construction::new();
    c.add_function("foo", "x", "2*x+3").unwrap();
    let p = c.add_point_from_expr("P", "foo(4)", "-foo(1)").unwrap();
    match &c.get(p).unwrap().status {
        ObjectStatus::Valid(MathValue::Point2(point)) => {
            assert_eq!(point.x, 11.0);
            assert_eq!(point.y, -5.0);
        }
        other => panic!("point was {other:?}"),
    }
}

#[test]
fn complete_function_definition_redefines_in_place() {
    let mut c = Construction::new();
    let a = c.add_scalar("a", 2.0).unwrap();
    let f = c.define_function(" f(x) = a*x + 3 ").unwrap();
    let g = c.define_function("g(t) = f(t) + 1").unwrap();
    assert_eq!(c.evaluate_function(g, 4.0), Ok(12.0));
    assert_eq!(c.define_function("f(y) = y^2").unwrap(), f);
    assert_eq!(c.evaluate_function(g, 4.0), Ok(17.0));
    assert_eq!(c.dependencies(f).unwrap(), &[]);
    assert_eq!(c.get(a).unwrap().kind, MathType::Scalar);
    assert!(matches!(
        c.define_function("broken"),
        Err(ConstructionError::InvalidOperation(_))
    ));
}
