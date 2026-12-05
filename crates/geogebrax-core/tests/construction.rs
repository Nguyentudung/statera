use geogebrax_core::binding::{BoundExpr, bind};
use geogebrax_core::construction::{
    Construction, ConstructionError, InvalidReason, MathType, MathValue, ObjectId, ObjectStatus,
    UndefinedReason,
};
use geogebrax_core::expression::Error as ExprError;
use geogebrax_core::expression::parse;
use geogebrax_core::viewport::Point2;

fn scalar(c: &Construction, id: ObjectId) -> f64 {
    match &c.get(id).unwrap().status {
        ObjectStatus::Valid(MathValue::Scalar(value)) => *value,
        other => panic!("expected scalar, got {other:?}"),
    }
}

fn point(c: &Construction, id: ObjectId) -> Point2 {
    match &c.get(id).unwrap().status {
        ObjectStatus::Valid(MathValue::Point2(value)) => *value,
        other => panic!("expected point, got {other:?}"),
    }
}

#[test]
fn registry_identity_labels_and_id_non_reuse() {
    let mut c = Construction::new();
    let a = c.add_scalar("a", 2.0).unwrap();
    let p = c.add_point("P", Point2 { x: 1.0, y: -2.0 }).unwrap();
    assert_eq!(c.get(a).unwrap().kind, MathType::Scalar);
    assert_eq!(c.by_label("P").unwrap().id, p);
    assert_eq!(
        c.add_scalar("a", 5.0),
        Err(ConstructionError::DuplicateLabel("a".into()))
    );
    assert!(matches!(
        c.add_scalar("1bad", 1.0),
        Err(ConstructionError::InvalidLabel(_))
    ));
    let before = c.evaluation_count(a).unwrap();
    c.rename(a, "alpha").unwrap();
    assert_eq!(c.by_label("a").map(|o| o.id), None);
    assert_eq!(c.by_label("alpha").unwrap().id, a);
    assert_eq!(c.evaluation_count(a).unwrap(), before);
    c.delete(a).unwrap();
    let next = c.add_scalar("a", 3.0).unwrap();
    assert!(next.0 > a.0);
    assert_eq!(c.get(a).map(|o| o.id), None);
}

#[test]
fn bound_references_survive_rename_and_recompute_incrementally() {
    let mut c = Construction::new();
    let a = c.add_scalar("a", 2.0).unwrap();
    let b = c.add_scalar_expr("b", "a^2+1").unwrap();
    let unrelated = c.add_scalar_expr("u", "sqrt(16)").unwrap();
    assert_eq!(c.dependencies(b).unwrap(), &[a]);
    assert_eq!(c.expression_source(b).unwrap(), Some("a^2+1"));
    c.rename(a, "alpha").unwrap();
    assert_eq!(scalar(&c, b), 5.0);
    let count = c.evaluation_count(unrelated).unwrap();
    c.set_scalar(a, 3.0).unwrap();
    assert_eq!(scalar(&c, b), 10.0);
    assert_eq!(c.last_evaluation_order(), &[a, b]);
    assert_eq!(c.evaluation_count(unrelated).unwrap(), count);
    assert_eq!(
        c.add_scalar_expr("old_name", "a+1"),
        Err(ConstructionError::UnknownReference("a".into()))
    );
}

#[test]
fn diamond_and_batched_sources_evaluate_once_in_topological_order() {
    let mut c = Construction::new();
    let a = c.add_scalar("a", 1.0).unwrap();
    let b = c.add_scalar("b", 2.0).unwrap();
    let left = c.add_scalar_expr("left", "a+b").unwrap();
    let right = c.add_scalar_expr("right", "a*b").unwrap();
    let total = c.add_scalar_expr("total", "left+right").unwrap();
    let other = c.add_scalar_expr("other", "7^2").unwrap();
    let counts: Vec<_> = [a, b, left, right, total, other]
        .map(|id| c.evaluation_count(id).unwrap())
        .to_vec();
    c.set_scalars(&[(a, 3.0), (b, 4.0)]).unwrap();
    assert_eq!(scalar(&c, total), 19.0);
    assert_eq!(c.last_evaluation_order(), &[a, b, left, right, total]);
    for (index, id) in [a, b, left, right, total].into_iter().enumerate() {
        assert_eq!(c.evaluation_count(id).unwrap(), counts[index] + 1);
    }
    assert_eq!(c.evaluation_count(other).unwrap(), counts[5]);
}

#[test]
fn cycles_bad_references_and_batch_errors_roll_back() {
    let mut c = Construction::new();
    let a = c.add_scalar("a", 1.0).unwrap();
    let b = c.add_scalar_expr("b", "a+1").unwrap();
    let d = c.add_scalar_expr("d", "b+1").unwrap();
    let revision = c.revision();
    let count = c.evaluation_count(d).unwrap();
    assert!(matches!(
        c.replace_scalar_expr(a, "d+1"),
        Err(ConstructionError::CircularDependency(_))
    ));
    assert!(matches!(
        c.replace_scalar_expr(b, "b+1"),
        Err(ConstructionError::CircularDependency(_))
    ));
    assert_eq!(
        c.replace_scalar_expr(b, "missing+1"),
        Err(ConstructionError::UnknownReference("missing".into()))
    );
    assert!(matches!(
        c.add_scalar_expr("self_ref", "self_ref+1"),
        Err(ConstructionError::CircularDependency(_))
    ));
    assert!(matches!(
        c.add_point_from_expr("Q", "Q+1", "0"),
        Err(ConstructionError::CircularDependency(_))
    ));
    assert_eq!(
        c.set_scalars(&[(a, 5.0), (ObjectId(999), 8.0)]),
        Err(ConstructionError::MissingDependency(ObjectId(999)))
    );
    assert_eq!(c.revision(), revision);
    assert_eq!(c.evaluation_count(d).unwrap(), count);
    assert_eq!(scalar(&c, a), 1.0);
    assert_eq!(scalar(&c, d), 3.0);
    c.set_scalar(a, 5.0).unwrap();
    assert_eq!(scalar(&c, d), 7.0);
}

#[test]
fn invalid_and_undefined_states_propagate_and_recover() {
    let mut c = Construction::new();
    let a = c.add_scalar("a", 2.0).unwrap();
    let b = c.add_scalar_expr("b", "a/0").unwrap();
    let d = c.add_scalar_expr("d", "b+1").unwrap();
    assert_eq!(
        c.get(b).unwrap().status,
        ObjectStatus::Undefined(UndefinedReason::Evaluation(ExprError::DivisionByZero))
    );
    assert_eq!(
        c.get(d).unwrap().status,
        ObjectStatus::Undefined(UndefinedReason::Upstream(b))
    );
    c.replace_scalar_expr(b, "a+").unwrap();
    assert!(matches!(
        c.get(b).unwrap().status,
        ObjectStatus::Invalid(InvalidReason::Expression(ExprError::Syntax { .. }))
    ));
    assert_eq!(
        c.get(d).unwrap().status,
        ObjectStatus::Undefined(UndefinedReason::Upstream(b))
    );
    assert_eq!(c.dependencies(b).unwrap(), &[]);
    c.replace_scalar_expr(b, "a/2").unwrap();
    assert_eq!(scalar(&c, d), 2.0);
    c.set_scalar(a, 8.0).unwrap();
    assert_eq!(scalar(&c, d), 5.0);
    let big = c.add_scalar_expr("big", "1e308*1e308").unwrap();
    assert_eq!(
        c.get(big).unwrap().status,
        ObjectStatus::Undefined(UndefinedReason::Evaluation(ExprError::NonFinite))
    );
}

#[test]
fn points_use_same_registry_and_point_dependencies() {
    let mut c = Construction::new();
    let scale = c.add_scalar("scale", 2.0).unwrap();
    let a = c.add_point_from_expr("A", "scale", "2*scale").unwrap();
    let b = c.add_point("B", Point2 { x: 6.0, y: 0.0 }).unwrap();
    let mid = c.add_midpoint("M", a, b).unwrap();
    assert_eq!(point(&c, mid), Point2 { x: 4.0, y: 2.0 });
    assert_eq!(c.dependencies(a).unwrap(), &[scale]);
    assert_eq!(c.dependencies(mid).unwrap(), &[a, b]);
    let b_count = c.evaluation_count(b).unwrap();
    c.set_scalar(scale, 4.0).unwrap();
    assert_eq!(point(&c, mid), Point2 { x: 5.0, y: 4.0 });
    assert_eq!(c.evaluation_count(b).unwrap(), b_count);
    assert!(matches!(
        c.add_scalar_expr("bad", "A+1"),
        Err(ConstructionError::WrongType { .. })
    ));
    assert!(matches!(
        c.add_midpoint("bad", scale, b),
        Err(ConstructionError::WrongType { .. })
    ));
    assert_eq!(
        c.set_point(mid, Point2 { x: 0.0, y: 0.0 }),
        Err(ConstructionError::InvalidOperation("not a free point"))
    );
}

#[test]
fn deletion_rejects_dependents_or_cascades_explicitly() {
    let mut c = Construction::new();
    let a = c.add_scalar("a", 2.0).unwrap();
    let b = c.add_scalar_expr("b", "a+1").unwrap();
    let d = c.add_scalar_expr("d", "b+1").unwrap();
    let other = c.add_scalar("other", 9.0).unwrap();
    assert_eq!(c.delete(a), Err(ConstructionError::HasDependents(a)));
    assert_eq!(scalar(&c, d), 4.0);
    assert_eq!(c.delete_cascade(a).unwrap(), vec![a, b, d]);
    assert!(c.get(a).is_none() && c.get(b).is_none() && c.get(d).is_none());
    assert_eq!(scalar(&c, other), 9.0);
    assert_eq!(
        c.add_midpoint("M", a, a),
        Err(ConstructionError::MissingDependency(a))
    );
}

#[test]
fn invalid_numeric_edits_are_atomic() {
    let mut c = Construction::new();
    let a = c.add_scalar("a", 2.0).unwrap();
    let revision = c.revision();
    assert_eq!(c.set_scalar(a, f64::NAN), Err(ConstructionError::NonFinite));
    assert_eq!(
        c.add_point(
            "P",
            Point2 {
                x: 0.0,
                y: f64::INFINITY
            }
        ),
        Err(ConstructionError::NonFinite)
    );
    assert!(matches!(
        c.add_point_from_expr("P", "a+", "1"),
        Err(ConstructionError::InvalidExpression(_))
    ));
    assert_eq!(c.revision(), revision);
    assert_eq!(scalar(&c, a), 2.0);
    assert!(c.by_label("P").is_none());
}

#[test]
fn binder_separates_function_local_from_captured_object() {
    let ast = parse("a*x+3").unwrap();
    let captured = ObjectId(42);
    let bound = bind(
        &ast,
        &["x"],
        &|name| -> Result<ObjectId, ConstructionError> {
            if name == "a" {
                Ok(captured)
            } else {
                Err(ConstructionError::UnknownReference(name.into()))
            }
        },
    )
    .unwrap();
    assert_eq!(
        bound.dependencies().into_iter().collect::<Vec<_>>(),
        vec![captured]
    );
    assert_eq!(
        bound.evaluate(
            &|id| {
                assert_eq!(id, captured);
                Ok(2.0)
            },
            &|name| {
                assert_eq!(name, "x");
                Ok(4.0)
            }
        ),
        Ok(11.0)
    );
    assert!(matches!(bound, BoundExpr::Binary { .. }));
}

#[test]
fn replacing_definition_rewires_reverse_edges() {
    let mut c = Construction::new();
    let a = c.add_scalar("a", 1.0).unwrap();
    let b = c.add_scalar("b", 10.0).unwrap();
    let result = c.add_scalar_expr("result", "a+1").unwrap();
    c.replace_scalar_expr(result, "b+1").unwrap();
    assert_eq!(c.dependencies(result).unwrap(), &[b]);
    let count = c.evaluation_count(result).unwrap();
    c.set_scalar(a, 5.0).unwrap();
    assert_eq!(c.evaluation_count(result).unwrap(), count);
    assert_eq!(scalar(&c, result), 11.0);
    c.set_scalar(b, 20.0).unwrap();
    assert_eq!(scalar(&c, result), 21.0);
    assert_eq!(c.evaluation_count(result).unwrap(), count + 1);
}
