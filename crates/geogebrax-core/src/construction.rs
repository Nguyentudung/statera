//! Typed mathematical objects and incremental dependency propagation.

use crate::binding::{self, BoundExpr};
use crate::expression::{self, Expr};
use crate::geometry::{self, Circle2, GeometryError, Line2, Polygon2};
use crate::viewport::Point2;
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObjectId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OperationId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MathType {
    Scalar,
    Point2,
    Vector2,
    Line2,
    Segment2,
    Ray2,
    Circle2,
    Polygon2,
    Intersections2,
    Function1,
    Point3,
    Plane3,
    Symbolic,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MathValue {
    Scalar(f64),
    Point2(Point2),
    Line2(Line2),
    Segment2(Point2, Point2),
    Ray2(Line2),
    Circle2(Circle2),
    Polygon2(Polygon2),
    Intersections2(Vec<Point2>),
    Function1(FunctionValue),
}

/// A bound function body with one lexical parameter; global references use object IDs.
#[derive(Debug, Clone, PartialEq)]
pub struct FunctionValue {
    pub parameter: String,
    pub body: BoundExpr,
}

#[derive(Debug, Clone, PartialEq)]
pub enum UndefinedReason {
    Upstream(ObjectId),
    Evaluation(expression::Error),
    NonFinite,
    Geometry(GeometryError),
}

#[derive(Debug, Clone, PartialEq)]
pub enum InvalidReason {
    Expression(expression::Error),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ObjectStatus {
    Valid(MathValue),
    Undefined(UndefinedReason),
    Invalid(InvalidReason),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ConstructionError {
    InvalidLabel(String),
    DuplicateLabel(String),
    UnknownReference(String),
    MissingDependency(ObjectId),
    WrongType {
        id: ObjectId,
        expected: MathType,
        actual: MathType,
    },
    CircularDependency(Vec<ObjectId>),
    HasDependents(ObjectId),
    InvalidExpression(expression::Error),
    InvalidOperation(&'static str),
    NonFinite,
    IdExhausted,
}

#[derive(Debug, Clone)]
pub struct ObjectRecord {
    pub id: ObjectId,
    pub label: String,
    pub kind: MathType,
    pub producer: OperationId,
    pub output_slot: usize,
    pub status: ObjectStatus,
    /// Incremented when this object's producer is recomputed.
    pub revision: u64,
}

#[derive(Debug, Clone)]
enum Definition {
    ScalarSource(f64),
    ScalarExpression {
        source: String,
        bound: Option<BoundExpr>,
        error: Option<expression::Error>,
    },
    Function {
        source: String,
        parameter: String,
        bound: Option<BoundExpr>,
        error: Option<expression::Error>,
    },
    PointSource(Point2),
    PointCoordinates {
        x: BoundExpr,
        y: BoundExpr,
    },
    Midpoint {
        a: ObjectId,
        b: ObjectId,
    },
    TwoPoints {
        a: ObjectId,
        b: ObjectId,
        kind: MathType,
    },
    CircleRadius {
        center: ObjectId,
        radius: BoundExpr,
    },
    CirclePoints {
        points: Vec<ObjectId>,
    },
    Polygon {
        points: Vec<ObjectId>,
    },
    Intersection {
        a: ObjectId,
        b: ObjectId,
    },
}

#[derive(Debug, Clone)]
struct OperationRecord {
    inputs: Vec<ObjectId>,
    outputs: Vec<ObjectId>,
    definition: Definition,
    evaluation_count: u64,
}

/// Single-writer registry. Definitions and IDs are independent of UI state.
#[derive(Debug, Default)]
pub struct Construction {
    objects: BTreeMap<ObjectId, ObjectRecord>,
    operations: BTreeMap<OperationId, OperationRecord>,
    labels: HashMap<String, ObjectId>,
    consumers: BTreeMap<ObjectId, BTreeSet<OperationId>>,
    next_object: u64,
    next_operation: u64,
    revision: u64,
    last_evaluation_order: Vec<ObjectId>,
}

impl Construction {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn get(&self, id: ObjectId) -> Option<&ObjectRecord> {
        self.objects.get(&id)
    }
    pub fn by_label(&self, label: &str) -> Option<&ObjectRecord> {
        self.labels.get(label).and_then(|id| self.get(*id))
    }
    pub fn objects(&self) -> impl Iterator<Item = &ObjectRecord> {
        self.objects.values()
    }
    pub fn dependencies(&self, id: ObjectId) -> Result<&[ObjectId], ConstructionError> {
        let obj = self
            .objects
            .get(&id)
            .ok_or(ConstructionError::MissingDependency(id))?;
        Ok(&self.operations[&obj.producer].inputs)
    }
    pub fn evaluation_count(&self, id: ObjectId) -> Result<u64, ConstructionError> {
        let obj = self
            .objects
            .get(&id)
            .ok_or(ConstructionError::MissingDependency(id))?;
        Ok(self.operations[&obj.producer].evaluation_count)
    }

    pub fn is_free_point(&self, id: ObjectId) -> bool {
        self.get(id).is_some_and(|obj| {
            obj.kind == MathType::Point2
                && matches!(
                    self.operations[&obj.producer].definition,
                    Definition::PointSource(_)
                )
        })
    }

    /// Output IDs evaluated in the most recent mathematical update.
    pub fn last_evaluation_order(&self) -> &[ObjectId] {
        &self.last_evaluation_order
    }

    /// Original text for a scalar expression. Bound IDs remain authoritative.
    pub fn expression_source(&self, id: ObjectId) -> Result<Option<&str>, ConstructionError> {
        let obj = self
            .get(id)
            .ok_or(ConstructionError::MissingDependency(id))?;
        Ok(match &self.operations[&obj.producer].definition {
            Definition::ScalarExpression { source, .. } | Definition::Function { source, .. } => {
                Some(source)
            }
            _ => None,
        })
    }

    /// Local parameter name for a one-variable function, if this object is one.
    pub fn function_parameter(&self, id: ObjectId) -> Result<Option<&str>, ConstructionError> {
        let obj = self
            .get(id)
            .ok_or(ConstructionError::MissingDependency(id))?;
        Ok(match &self.operations[&obj.producer].definition {
            Definition::Function { parameter, .. } => Some(parameter),
            _ => None,
        })
    }

    fn check_label(&self, label: &str, except: Option<ObjectId>) -> Result<(), ConstructionError> {
        if !Self::valid_identifier(label) {
            return Err(ConstructionError::InvalidLabel(label.into()));
        }
        if self.labels.get(label).is_some_and(|id| Some(*id) != except) {
            return Err(ConstructionError::DuplicateLabel(label.into()));
        }
        Ok(())
    }

    fn valid_identifier(label: &str) -> bool {
        let mut chars = label.chars();
        matches!(chars.next(), Some('a'..='z' | 'A'..='Z' | '_'))
            && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !matches!(
                label,
                "pi" | "e" | "sin" | "cos" | "tan" | "sqrt" | "log" | "ln" | "exp" | "abs"
            )
    }

    fn next_ids(&self) -> Result<(ObjectId, OperationId), ConstructionError> {
        Ok((
            ObjectId(
                self.next_object
                    .checked_add(1)
                    .ok_or(ConstructionError::IdExhausted)?,
            ),
            OperationId(
                self.next_operation
                    .checked_add(1)
                    .ok_or(ConstructionError::IdExhausted)?,
            ),
        ))
    }

    fn insert(
        &mut self,
        label: &str,
        kind: MathType,
        definition: Definition,
        inputs: Vec<ObjectId>,
    ) -> Result<ObjectId, ConstructionError> {
        self.check_label(label, None)?;
        for id in &inputs {
            if !self.objects.contains_key(id) {
                return Err(ConstructionError::MissingDependency(*id));
            }
        }
        let (id, op) = self.next_ids()?;
        self.next_object = id.0;
        self.next_operation = op.0;
        self.labels.insert(label.into(), id);
        self.objects.insert(
            id,
            ObjectRecord {
                id,
                label: label.into(),
                kind,
                producer: op,
                output_slot: 0,
                status: ObjectStatus::Undefined(UndefinedReason::NonFinite),
                revision: 0,
            },
        );
        for input in &inputs {
            self.consumers.entry(*input).or_default().insert(op);
        }
        self.operations.insert(
            op,
            OperationRecord {
                inputs,
                outputs: vec![id],
                definition,
                evaluation_count: 0,
            },
        );
        self.recompute(&BTreeSet::from([op]));
        Ok(id)
    }

    pub fn add_scalar(&mut self, label: &str, value: f64) -> Result<ObjectId, ConstructionError> {
        if !value.is_finite() {
            return Err(ConstructionError::NonFinite);
        }
        self.insert(
            label,
            MathType::Scalar,
            Definition::ScalarSource(value),
            vec![],
        )
    }

    pub fn add_point(&mut self, label: &str, point: Point2) -> Result<ObjectId, ConstructionError> {
        if !point.x.is_finite() || !point.y.is_finite() {
            return Err(ConstructionError::NonFinite);
        }
        self.insert(
            label,
            MathType::Point2,
            Definition::PointSource(point),
            vec![],
        )
    }

    /// Syntax errors create an editable Invalid object. Unknown or wrong-type references reject the edit.
    pub fn add_scalar_expr(
        &mut self,
        label: &str,
        source: &str,
    ) -> Result<ObjectId, ConstructionError> {
        self.check_label(label, None)?;
        let (definition, inputs) = self.compile_scalar(source, Some(label))?;
        self.insert(label, MathType::Scalar, definition, inputs)
    }

    /// Creates a first-class function in the same registry as scalars and points.
    pub fn add_function(
        &mut self,
        label: &str,
        parameter: &str,
        source: &str,
    ) -> Result<ObjectId, ConstructionError> {
        self.check_label(label, None)?;
        let (definition, inputs) = self.compile_function(label, parameter, source, true)?;
        self.insert(label, MathType::Function1, definition, inputs)
    }

    /// Parse `name(parameter) = expression`; an existing function is redefined in place.
    pub fn define_function(&mut self, input: &str) -> Result<ObjectId, ConstructionError> {
        let (header, source) = input
            .split_once('=')
            .ok_or(ConstructionError::InvalidOperation(
                "expected function definition",
            ))?;
        let header = header.trim();
        let open = header.find('(').ok_or(ConstructionError::InvalidOperation(
            "expected function parameter",
        ))?;
        if !header.ends_with(')') {
            return Err(ConstructionError::InvalidOperation("expected closing ')'"));
        }
        let label = header[..open].trim();
        let parameter = header[open + 1..header.len() - 1].trim();
        if let Some(obj) = self.by_label(label) {
            let id = obj.id;
            self.redefine_function(id, parameter, source.trim())?;
            Ok(id)
        } else {
            self.add_function(label, parameter, source.trim())
        }
    }

    /// Keeps the function's ID and all references to it while replacing its body.
    pub fn redefine_function(
        &mut self,
        id: ObjectId,
        parameter: &str,
        source: &str,
    ) -> Result<(), ConstructionError> {
        self.require_type(id, MathType::Function1)?;
        let label = self.objects[&id].label.clone();
        let (definition, inputs) = self.compile_function(&label, parameter, source, false)?;
        self.replace(id, definition, inputs)
    }

    /// Evaluates at a finite real input. Domain failures remain typed expression errors.
    pub fn evaluate_function(&self, id: ObjectId, x: f64) -> Result<f64, expression::Error> {
        expression::finite(x)?;
        let obj = self.get(id).ok_or(expression::Error::MissingObject(id.0))?;
        if obj.kind != MathType::Function1 {
            return Err(expression::Error::WrongObjectType(id.0));
        }
        let function = match &obj.status {
            ObjectStatus::Valid(MathValue::Function1(value)) => value,
            _ => return Err(expression::Error::UndefinedObject(id.0)),
        };
        let scalar = |ref_id: ObjectId| match self.get(ref_id) {
            Some(ObjectRecord {
                status: ObjectStatus::Valid(MathValue::Scalar(value)),
                ..
            }) => Ok(*value),
            Some(_) => Err(expression::Error::UndefinedObject(ref_id.0)),
            None => Err(expression::Error::MissingObject(ref_id.0)),
        };
        let local = |name: &str| {
            if name == function.parameter {
                Ok(x)
            } else {
                Err(expression::Error::UnknownVariable(name.into()))
            }
        };
        let call = |ref_id, arg| self.evaluate_function(ref_id, arg);
        function
            .body
            .evaluate_with_functions(&scalar, &local, &call)
    }

    pub fn add_point_from_expr(
        &mut self,
        label: &str,
        x: &str,
        y: &str,
    ) -> Result<ObjectId, ConstructionError> {
        self.check_label(label, None)?;
        let parsed_x = expression::parse(x).map_err(ConstructionError::InvalidExpression)?;
        let parsed_y = expression::parse(y).map_err(ConstructionError::InvalidExpression)?;
        if Self::mentions(&parsed_x, label) || Self::mentions(&parsed_y, label) {
            let id = self.next_ids()?.0;
            return Err(ConstructionError::CircularDependency(vec![id, id]));
        }
        let x = self.bind_scalar(&parsed_x)?;
        let y = self.bind_scalar(&parsed_y)?;
        let inputs = x.dependencies().union(&y.dependencies()).copied().collect();
        self.insert(
            label,
            MathType::Point2,
            Definition::PointCoordinates { x, y },
            inputs,
        )
    }

    pub fn add_midpoint(
        &mut self,
        label: &str,
        a: ObjectId,
        b: ObjectId,
    ) -> Result<ObjectId, ConstructionError> {
        self.require_type(a, MathType::Point2)?;
        self.require_type(b, MathType::Point2)?;
        let inputs = BTreeSet::from([a, b]).into_iter().collect();
        self.insert(
            label,
            MathType::Point2,
            Definition::Midpoint { a, b },
            inputs,
        )
    }

    /// A line, segment, or ray produced by two existing point objects.
    pub fn add_two_point_geometry(
        &mut self,
        label: &str,
        kind: MathType,
        a: ObjectId,
        b: ObjectId,
    ) -> Result<ObjectId, ConstructionError> {
        if !matches!(kind, MathType::Line2 | MathType::Segment2 | MathType::Ray2) {
            return Err(ConstructionError::InvalidOperation(
                "expected line, segment, or ray",
            ));
        }
        self.require_type(a, MathType::Point2)?;
        self.require_type(b, MathType::Point2)?;
        self.insert(
            label,
            kind,
            Definition::TwoPoints { a, b, kind },
            BTreeSet::from([a, b]).into_iter().collect(),
        )
    }

    pub fn add_circle_radius(
        &mut self,
        label: &str,
        center: ObjectId,
        source: &str,
    ) -> Result<ObjectId, ConstructionError> {
        self.require_type(center, MathType::Point2)?;
        let expr = expression::parse(source).map_err(ConstructionError::InvalidExpression)?;
        let radius = self.bind_scalar(&expr)?;
        let mut inputs = radius.dependencies();
        inputs.insert(center);
        self.insert(
            label,
            MathType::Circle2,
            Definition::CircleRadius { center, radius },
            inputs.into_iter().collect(),
        )
    }

    pub fn add_circle_points(
        &mut self,
        label: &str,
        points: &[ObjectId],
    ) -> Result<ObjectId, ConstructionError> {
        if !matches!(points.len(), 2 | 3) {
            return Err(ConstructionError::InvalidOperation(
                "circle needs two or three points",
            ));
        }
        for id in points {
            self.require_type(*id, MathType::Point2)?;
        }
        self.insert(
            label,
            MathType::Circle2,
            Definition::CirclePoints {
                points: points.into(),
            },
            points
                .iter()
                .copied()
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect(),
        )
    }

    pub fn add_polygon(
        &mut self,
        label: &str,
        points: &[ObjectId],
    ) -> Result<ObjectId, ConstructionError> {
        if points.len() < 3 {
            return Err(ConstructionError::InvalidOperation(
                "polygon needs at least three points",
            ));
        }
        for id in points {
            self.require_type(*id, MathType::Point2)?;
        }
        self.insert(
            label,
            MathType::Polygon2,
            Definition::Polygon {
                points: points.into(),
            },
            points
                .iter()
                .copied()
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect(),
        )
    }

    pub fn add_intersections(
        &mut self,
        label: &str,
        a: ObjectId,
        b: ObjectId,
    ) -> Result<ObjectId, ConstructionError> {
        let left = self
            .get(a)
            .ok_or(ConstructionError::MissingDependency(a))?
            .kind;
        let right = self
            .get(b)
            .ok_or(ConstructionError::MissingDependency(b))?
            .kind;
        if !matches!(
            (left, right),
            (MathType::Line2, MathType::Line2)
                | (MathType::Line2, MathType::Circle2)
                | (MathType::Circle2, MathType::Line2)
                | (MathType::Circle2, MathType::Circle2)
        ) {
            return Err(ConstructionError::InvalidOperation(
                "intersection needs lines or circles",
            ));
        }
        self.insert(
            label,
            MathType::Intersections2,
            Definition::Intersection { a, b },
            BTreeSet::from([a, b]).into_iter().collect(),
        )
    }

    fn require_type(&self, id: ObjectId, expected: MathType) -> Result<(), ConstructionError> {
        let obj = self
            .get(id)
            .ok_or(ConstructionError::MissingDependency(id))?;
        if obj.kind == expected {
            Ok(())
        } else {
            Err(ConstructionError::WrongType {
                id,
                expected,
                actual: obj.kind,
            })
        }
    }

    fn mentions(expr: &Expr, label: &str) -> bool {
        match expr {
            Expr::Variable(name) => name == label,
            Expr::Neg(inner) => Self::mentions(inner, label),
            Expr::Call { name, arg } => name == label || Self::mentions(arg, label),
            Expr::Binary { lhs, rhs, .. } => {
                Self::mentions(lhs, label) || Self::mentions(rhs, label)
            }
            Expr::Number(_) => false,
        }
    }

    fn bind_scalar(&self, expr: &Expr) -> Result<BoundExpr, ConstructionError> {
        self.bind_expression(expr, &[])
    }

    fn bind_expression(
        &self,
        expr: &Expr,
        locals: &[&str],
    ) -> Result<BoundExpr, ConstructionError> {
        let resolve = |name: &str, kind| {
            let obj = self
                .by_label(name)
                .ok_or_else(|| ConstructionError::UnknownReference(name.into()))?;
            self.require_type(obj.id, kind)?;
            Ok(obj.id)
        };
        binding::bind_with_functions(
            expr,
            locals,
            &|name| resolve(name, MathType::Scalar),
            &|name| resolve(name, MathType::Function1),
        )
    }

    fn compile_function(
        &self,
        label: &str,
        parameter: &str,
        source: &str,
        new: bool,
    ) -> Result<(Definition, Vec<ObjectId>), ConstructionError> {
        if !Self::valid_identifier(parameter) {
            return Err(ConstructionError::InvalidLabel(parameter.into()));
        }
        match expression::parse(source) {
            Ok(parsed) => {
                if new && Self::mentions(&parsed, label) {
                    let id = self.next_ids()?.0;
                    return Err(ConstructionError::CircularDependency(vec![id, id]));
                }
                let bound = self.bind_expression(&parsed, &[parameter])?;
                let inputs = bound.dependencies().into_iter().collect();
                Ok((
                    Definition::Function {
                        source: source.into(),
                        parameter: parameter.into(),
                        bound: Some(bound),
                        error: None,
                    },
                    inputs,
                ))
            }
            Err(error) => Ok((
                Definition::Function {
                    source: source.into(),
                    parameter: parameter.into(),
                    bound: None,
                    error: Some(error),
                },
                vec![],
            )),
        }
    }

    fn compile_scalar(
        &self,
        source: &str,
        self_label: Option<&str>,
    ) -> Result<(Definition, Vec<ObjectId>), ConstructionError> {
        match expression::parse(source) {
            Ok(parsed) => {
                if self_label.is_some_and(|label| Self::mentions(&parsed, label)) {
                    let id = self.next_ids()?.0;
                    return Err(ConstructionError::CircularDependency(vec![id, id]));
                }
                let bound = self.bind_scalar(&parsed)?;
                let inputs = bound.dependencies().into_iter().collect();
                Ok((
                    Definition::ScalarExpression {
                        source: source.into(),
                        bound: Some(bound),
                        error: None,
                    },
                    inputs,
                ))
            }
            Err(error) => Ok((
                Definition::ScalarExpression {
                    source: source.into(),
                    bound: None,
                    error: Some(error),
                },
                vec![],
            )),
        }
    }

    pub fn rename(&mut self, id: ObjectId, label: &str) -> Result<(), ConstructionError> {
        let old = self
            .get(id)
            .ok_or(ConstructionError::MissingDependency(id))?
            .label
            .clone();
        self.check_label(label, Some(id))?;
        if old == label {
            return Ok(());
        }
        self.labels.remove(&old);
        self.labels.insert(label.into(), id);
        self.objects.get_mut(&id).unwrap().label = label.into();
        self.revision += 1;
        Ok(())
    }

    pub fn set_scalar(&mut self, id: ObjectId, value: f64) -> Result<(), ConstructionError> {
        self.set_scalars(&[(id, value)])
    }

    /// Validate every edit before changing any source; shared descendants run once.
    pub fn set_scalars(&mut self, edits: &[(ObjectId, f64)]) -> Result<(), ConstructionError> {
        let mut roots = BTreeSet::new();
        let mut seen = BTreeSet::new();
        for (id, value) in edits {
            if !value.is_finite() {
                return Err(ConstructionError::NonFinite);
            }
            if !seen.insert(*id) {
                return Err(ConstructionError::InvalidOperation("duplicate source edit"));
            }
            self.require_type(*id, MathType::Scalar)?;
            let op = self.objects[id].producer;
            if !matches!(self.operations[&op].definition, Definition::ScalarSource(_)) {
                return Err(ConstructionError::InvalidOperation("not a free scalar"));
            }
            roots.insert(op);
        }
        if roots.is_empty() {
            return Ok(());
        }
        for (id, value) in edits {
            let op = self.objects[id].producer;
            self.operations.get_mut(&op).unwrap().definition = Definition::ScalarSource(*value);
        }
        self.recompute(&roots);
        Ok(())
    }

    pub fn set_point(&mut self, id: ObjectId, point: Point2) -> Result<(), ConstructionError> {
        if !point.x.is_finite() || !point.y.is_finite() {
            return Err(ConstructionError::NonFinite);
        }
        self.require_type(id, MathType::Point2)?;
        let op = self.objects[&id].producer;
        if !matches!(self.operations[&op].definition, Definition::PointSource(_)) {
            return Err(ConstructionError::InvalidOperation("not a free point"));
        }
        self.operations.get_mut(&op).unwrap().definition = Definition::PointSource(point);
        self.recompute(&BTreeSet::from([op]));
        Ok(())
    }

    pub fn replace_scalar_expr(
        &mut self,
        id: ObjectId,
        source: &str,
    ) -> Result<(), ConstructionError> {
        self.require_type(id, MathType::Scalar)?;
        let (definition, inputs) = self.compile_scalar(source, None)?;
        self.replace(id, definition, inputs)
    }

    /// Replaces the producer definition after checking all new edges for cycles.
    fn replace(
        &mut self,
        id: ObjectId,
        definition: Definition,
        inputs: Vec<ObjectId>,
    ) -> Result<(), ConstructionError> {
        let op = self.objects[&id].producer;
        for input in &inputs {
            if !self.objects.contains_key(input) {
                return Err(ConstructionError::MissingDependency(*input));
            }
            if let Some(path) = self.path(id, *input) {
                let mut cycle = path;
                cycle.push(id);
                return Err(ConstructionError::CircularDependency(cycle));
            }
        }
        let old = self.operations[&op].inputs.clone();
        for input in old {
            self.consumers.get_mut(&input).unwrap().remove(&op);
        }
        for input in &inputs {
            self.consumers.entry(*input).or_default().insert(op);
        }
        let record = self.operations.get_mut(&op).unwrap();
        record.inputs = inputs;
        record.definition = definition;
        self.recompute(&BTreeSet::from([op]));
        Ok(())
    }

    /// Object-level path through producer outputs, used only for structural edits.
    fn path(&self, start: ObjectId, end: ObjectId) -> Option<Vec<ObjectId>> {
        let mut queue = VecDeque::from([start]);
        let mut parent = BTreeMap::new();
        parent.insert(start, None);
        while let Some(current) = queue.pop_front() {
            if current == end {
                let mut out = vec![current];
                let mut cursor = current;
                while let Some(prev) = parent[&cursor] {
                    out.push(prev);
                    cursor = prev;
                }
                out.reverse();
                return Some(out);
            }
            if let Some(ops) = self.consumers.get(&current) {
                for op in ops {
                    for output in &self.operations[op].outputs {
                        if !parent.contains_key(output) {
                            parent.insert(*output, Some(current));
                            queue.push_back(*output);
                        }
                    }
                }
            }
        }
        None
    }

    fn recompute(&mut self, roots: &BTreeSet<OperationId>) {
        let mut affected = roots.clone();
        let mut queue: VecDeque<_> = roots.iter().copied().collect();
        while let Some(op) = queue.pop_front() {
            for output in &self.operations[&op].outputs {
                if let Some(consumers) = self.consumers.get(output) {
                    for next in consumers {
                        if affected.insert(*next) {
                            queue.push_back(*next);
                        }
                    }
                }
            }
        }
        let mut indegree: BTreeMap<_, usize> = affected.iter().map(|op| (*op, 0)).collect();
        for op in &affected {
            for input in &self.operations[op].inputs {
                let producer = self.objects[input].producer;
                if affected.contains(&producer) {
                    *indegree.get_mut(op).unwrap() += 1;
                }
            }
        }
        let mut ready: BTreeSet<_> = indegree
            .iter()
            .filter_map(|(id, n)| (*n == 0).then_some(*id))
            .collect();
        let revision = self.revision + 1;
        self.last_evaluation_order.clear();
        while let Some(op) = ready.pop_first() {
            let status = self.evaluate(op);
            let outputs = self.operations[&op].outputs.clone();
            self.operations.get_mut(&op).unwrap().evaluation_count += 1;
            for output in outputs {
                self.last_evaluation_order.push(output);
                let obj = self.objects.get_mut(&output).unwrap();
                obj.status = status.clone();
                obj.revision = revision;
                if let Some(consumers) = self.consumers.get(&output) {
                    for next in consumers {
                        if let Some(n) = indegree.get_mut(next) {
                            *n -= 1;
                            if *n == 0 {
                                ready.insert(*next);
                            }
                        }
                    }
                }
            }
        }
        self.revision = revision;
    }

    fn evaluate(&self, op: OperationId) -> ObjectStatus {
        let record = &self.operations[&op];
        for input in &record.inputs {
            if !matches!(self.objects[input].status, ObjectStatus::Valid(_)) {
                return ObjectStatus::Undefined(UndefinedReason::Upstream(*input));
            }
        }
        let scalar = |id: ObjectId| match &self.objects[&id].status {
            ObjectStatus::Valid(MathValue::Scalar(value)) => Ok(*value),
            _ => unreachable!("binding validates scalar input types"),
        };
        let local = |name: &str| Err(expression::Error::UnknownVariable(name.into()));
        let function = |id, x| self.evaluate_function(id, x);
        let point = |id: ObjectId| match &self.objects[&id].status {
            ObjectStatus::Valid(MathValue::Point2(value)) => *value,
            _ => unreachable!("point input type was checked"),
        };
        match &record.definition {
            Definition::ScalarSource(value) => ObjectStatus::Valid(MathValue::Scalar(*value)),
            Definition::PointSource(point) => ObjectStatus::Valid(MathValue::Point2(*point)),
            Definition::ScalarExpression { bound, error, .. } => {
                if let Some(error) = error {
                    return ObjectStatus::Invalid(InvalidReason::Expression(error.clone()));
                }
                match bound
                    .as_ref()
                    .unwrap()
                    .evaluate_with_functions(&scalar, &local, &function)
                {
                    Ok(value) => ObjectStatus::Valid(MathValue::Scalar(value)),
                    Err(error) => ObjectStatus::Undefined(UndefinedReason::Evaluation(error)),
                }
            }
            Definition::Function {
                parameter,
                bound,
                error,
                ..
            } => {
                if let Some(error) = error {
                    ObjectStatus::Invalid(InvalidReason::Expression(error.clone()))
                } else {
                    ObjectStatus::Valid(MathValue::Function1(FunctionValue {
                        parameter: parameter.clone(),
                        body: bound.as_ref().unwrap().clone(),
                    }))
                }
            }
            Definition::PointCoordinates { x, y } => {
                match (
                    x.evaluate_with_functions(&scalar, &local, &function),
                    y.evaluate_with_functions(&scalar, &local, &function),
                ) {
                    (Ok(x), Ok(y)) => ObjectStatus::Valid(MathValue::Point2(Point2 { x, y })),
                    (Err(error), _) | (_, Err(error)) => {
                        ObjectStatus::Undefined(UndefinedReason::Evaluation(error))
                    }
                }
            }
            Definition::Midpoint { a, b } => {
                let (a, b) = (point(*a), point(*b));
                let p = Point2 {
                    x: a.x / 2.0 + b.x / 2.0,
                    y: a.y / 2.0 + b.y / 2.0,
                };
                if p.x.is_finite() && p.y.is_finite() {
                    ObjectStatus::Valid(MathValue::Point2(p))
                } else {
                    ObjectStatus::Undefined(UndefinedReason::NonFinite)
                }
            }
            Definition::TwoPoints { a, b, kind } => {
                let (a, b) = (point(*a), point(*b));
                match Line2::through(a, b) {
                    Ok(line) => ObjectStatus::Valid(match kind {
                        MathType::Line2 => MathValue::Line2(line),
                        MathType::Segment2 => MathValue::Segment2(a, b),
                        MathType::Ray2 => MathValue::Ray2(line),
                        _ => unreachable!("geometry kind checked before insert"),
                    }),
                    Err(error) => ObjectStatus::Undefined(UndefinedReason::Geometry(error)),
                }
            }
            Definition::CircleRadius { center, radius } => {
                match radius.evaluate_with_functions(&scalar, &local, &function) {
                    Ok(value) => match Circle2::new(point(*center), value) {
                        Ok(circle) => ObjectStatus::Valid(MathValue::Circle2(circle)),
                        Err(error) => ObjectStatus::Undefined(UndefinedReason::Geometry(error)),
                    },
                    Err(error) => ObjectStatus::Undefined(UndefinedReason::Evaluation(error)),
                }
            }
            Definition::CirclePoints { points } => {
                let result = if points.len() == 2 {
                    Circle2::through(point(points[0]), point(points[1]))
                } else {
                    Circle2::through_three(point(points[0]), point(points[1]), point(points[2]))
                };
                match result {
                    Ok(circle) => ObjectStatus::Valid(MathValue::Circle2(circle)),
                    Err(error) => ObjectStatus::Undefined(UndefinedReason::Geometry(error)),
                }
            }
            Definition::Polygon { points } => {
                match Polygon2::new(points.iter().map(|id| point(*id)).collect()) {
                    Ok(polygon) => ObjectStatus::Valid(MathValue::Polygon2(polygon)),
                    Err(error) => ObjectStatus::Undefined(UndefinedReason::Geometry(error)),
                }
            }
            Definition::Intersection { a, b } => {
                let left = &self.objects[a].status;
                let right = &self.objects[b].status;
                if match (left, right) {
                    (
                        ObjectStatus::Valid(MathValue::Line2(x)),
                        ObjectStatus::Valid(MathValue::Line2(y)),
                    ) => geometry::lines_coincident(*x, *y),
                    (
                        ObjectStatus::Valid(MathValue::Circle2(x)),
                        ObjectStatus::Valid(MathValue::Circle2(y)),
                    ) => x == y,
                    _ => false,
                } {
                    return ObjectStatus::Undefined(UndefinedReason::Geometry(
                        GeometryError::InfiniteIntersections,
                    ));
                }
                let points = match (left, right) {
                    (
                        ObjectStatus::Valid(MathValue::Line2(x)),
                        ObjectStatus::Valid(MathValue::Line2(y)),
                    ) => geometry::line_line(*x, *y),
                    (
                        ObjectStatus::Valid(MathValue::Line2(x)),
                        ObjectStatus::Valid(MathValue::Circle2(y)),
                    ) => geometry::line_circle(*x, *y),
                    (
                        ObjectStatus::Valid(MathValue::Circle2(x)),
                        ObjectStatus::Valid(MathValue::Line2(y)),
                    ) => geometry::line_circle(*y, *x),
                    (
                        ObjectStatus::Valid(MathValue::Circle2(x)),
                        ObjectStatus::Valid(MathValue::Circle2(y)),
                    ) => geometry::circle_circle(*x, *y),
                    _ => unreachable!("intersection input types were checked"),
                };
                ObjectStatus::Valid(MathValue::Intersections2(points))
            }
        }
    }

    pub fn delete(&mut self, id: ObjectId) -> Result<(), ConstructionError> {
        if !self.objects.contains_key(&id) {
            return Err(ConstructionError::MissingDependency(id));
        }
        if self.consumers.get(&id).is_some_and(|s| !s.is_empty()) {
            return Err(ConstructionError::HasDependents(id));
        }
        self.remove_one(id);
        self.revision += 1;
        Ok(())
    }

    /// Explicitly deletes the object and all descendants, avoiding dangling references.
    pub fn delete_cascade(&mut self, id: ObjectId) -> Result<Vec<ObjectId>, ConstructionError> {
        if !self.objects.contains_key(&id) {
            return Err(ConstructionError::MissingDependency(id));
        }
        let mut removed = BTreeSet::from([id]);
        let mut queue = VecDeque::from([id]);
        while let Some(current) = queue.pop_front() {
            if let Some(consumers) = self.consumers.get(&current) {
                for op in consumers {
                    for output in &self.operations[op].outputs {
                        if removed.insert(*output) {
                            queue.push_back(*output);
                        }
                    }
                }
            }
        }
        for obj in &removed {
            self.remove_one(*obj);
        }
        self.revision += 1;
        Ok(removed.into_iter().collect())
    }

    fn remove_one(&mut self, id: ObjectId) {
        let obj = self.objects.remove(&id).unwrap();
        self.labels.remove(&obj.label);
        let op = self.operations.remove(&obj.producer).unwrap();
        for input in op.inputs {
            if let Some(set) = self.consumers.get_mut(&input) {
                set.remove(&obj.producer);
            }
        }
        self.consumers.remove(&id);
    }
}
