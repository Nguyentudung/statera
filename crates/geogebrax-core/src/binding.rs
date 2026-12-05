//! Resolves parsed names to stable construction IDs; locals are reserved for functions.

use crate::construction::ObjectId;
use crate::expression::{self, BinaryOp, Expr};
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq)]
pub enum BoundExpr {
    Number(f64),
    Reference(ObjectId),
    Local(String),
    Neg(Box<Self>),
    Binary {
        op: BinaryOp,
        lhs: Box<Self>,
        rhs: Box<Self>,
    },
    Call {
        name: String,
        arg: Box<Self>,
    },
    FunctionCall {
        function: ObjectId,
        arg: Box<Self>,
    },
}

/// `resolve` must return a scalar object ID or a typed binding error.
pub fn bind<E>(
    expr: &Expr,
    locals: &[&str],
    resolve: &impl Fn(&str) -> Result<ObjectId, E>,
) -> Result<BoundExpr, E> {
    bind_with_functions(expr, locals, resolve, resolve)
}

/// Resolve globals by their mathematical type; function parameters are lexical locals.
pub fn bind_with_functions<E>(
    expr: &Expr,
    locals: &[&str],
    resolve_scalar: &impl Fn(&str) -> Result<ObjectId, E>,
    resolve_function: &impl Fn(&str) -> Result<ObjectId, E>,
) -> Result<BoundExpr, E> {
    Ok(match expr {
        Expr::Number(value) => BoundExpr::Number(*value),
        Expr::Variable(name) => match name.as_str() {
            "pi" => BoundExpr::Number(std::f64::consts::PI),
            "e" => BoundExpr::Number(std::f64::consts::E),
            _ if locals.contains(&name.as_str()) => BoundExpr::Local(name.clone()),
            _ => BoundExpr::Reference(resolve_scalar(name)?),
        },
        Expr::Neg(inner) => BoundExpr::Neg(Box::new(bind_with_functions(
            inner,
            locals,
            resolve_scalar,
            resolve_function,
        )?)),
        Expr::Binary { op, lhs, rhs } => BoundExpr::Binary {
            op: *op,
            lhs: Box::new(bind_with_functions(
                lhs,
                locals,
                resolve_scalar,
                resolve_function,
            )?),
            rhs: Box::new(bind_with_functions(
                rhs,
                locals,
                resolve_scalar,
                resolve_function,
            )?),
        },
        Expr::Call { name, arg } => {
            let arg = Box::new(bind_with_functions(
                arg,
                locals,
                resolve_scalar,
                resolve_function,
            )?);
            if expression::is_function(name) {
                BoundExpr::Call {
                    name: name.clone(),
                    arg,
                }
            } else {
                BoundExpr::FunctionCall {
                    function: resolve_function(name)?,
                    arg,
                }
            }
        }
    })
}

impl BoundExpr {
    pub fn dependencies(&self) -> BTreeSet<ObjectId> {
        let mut out = BTreeSet::new();
        self.collect(&mut out);
        out
    }

    fn collect(&self, out: &mut BTreeSet<ObjectId>) {
        match self {
            Self::Reference(id) => {
                out.insert(*id);
            }
            Self::Neg(inner) | Self::Call { arg: inner, .. } => inner.collect(out),
            Self::FunctionCall { function, arg } => {
                out.insert(*function);
                arg.collect(out);
            }
            Self::Binary { lhs, rhs, .. } => {
                lhs.collect(out);
                rhs.collect(out);
            }
            Self::Number(_) | Self::Local(_) => {}
        }
    }

    pub fn evaluate(
        &self,
        reference: &impl Fn(ObjectId) -> Result<f64, expression::Error>,
        local: &impl Fn(&str) -> Result<f64, expression::Error>,
    ) -> Result<f64, expression::Error> {
        self.evaluate_with_functions(reference, local, &|id, _| {
            Err(expression::Error::UnknownFunction(format!(
                "object {}",
                id.0
            )))
        })
    }

    pub fn evaluate_with_functions(
        &self,
        reference: &impl Fn(ObjectId) -> Result<f64, expression::Error>,
        local: &impl Fn(&str) -> Result<f64, expression::Error>,
        function: &impl Fn(ObjectId, f64) -> Result<f64, expression::Error>,
    ) -> Result<f64, expression::Error> {
        match self {
            Self::Number(value) => expression::finite(*value),
            Self::Reference(id) => expression::finite(reference(*id)?),
            Self::Local(name) => expression::finite(local(name)?),
            Self::Neg(inner) => {
                expression::finite(-inner.evaluate_with_functions(reference, local, function)?)
            }
            Self::Binary { op, lhs, rhs } => expression::eval_binary(
                *op,
                lhs.evaluate_with_functions(reference, local, function)?,
                rhs.evaluate_with_functions(reference, local, function)?,
            ),
            Self::Call { name, arg } => expression::eval_function(
                name,
                arg.evaluate_with_functions(reference, local, function)?,
            ),
            Self::FunctionCall { function: id, arg } => function(
                *id,
                arg.evaluate_with_functions(reference, local, function)?,
            ),
        }
    }
}
