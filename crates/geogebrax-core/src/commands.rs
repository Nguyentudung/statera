//! Syntax parsing and object binding for the first geometry commands.

use crate::construction::{Construction, ConstructionError, MathType, ObjectId};
use crate::viewport::Point2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    pub label: String,
    pub name: String,
    pub args: Vec<String>,
}

pub fn parse(input: &str) -> Result<Command, ConstructionError> {
    let (label, body) = input
        .split_once('=')
        .ok_or(ConstructionError::InvalidOperation(
            "expected name = Command(...)",
        ))?;
    let body = body.trim();
    let open = body.find('(').ok_or(ConstructionError::InvalidOperation(
        "expected command arguments",
    ))?;
    if !body.ends_with(')') {
        return Err(ConstructionError::InvalidOperation("expected closing ')'"));
    }
    let mut args = Vec::new();
    let mut depth = 0usize;
    let mut start = open + 1;
    for (offset, ch) in body[open + 1..body.len() - 1].char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth = depth
                    .checked_sub(1)
                    .ok_or(ConstructionError::InvalidOperation(
                        "unbalanced parentheses",
                    ))?
            }
            ',' if depth == 0 => {
                args.push(body[start..open + 1 + offset].trim().to_owned());
                start = open + 2 + offset;
            }
            _ => {}
        }
    }
    if depth != 0 {
        return Err(ConstructionError::InvalidOperation(
            "unbalanced parentheses",
        ));
    }
    args.push(body[start..body.len() - 1].trim().to_owned());
    if args.iter().any(String::is_empty) {
        return Err(ConstructionError::InvalidOperation(
            "empty command argument",
        ));
    }
    Ok(Command {
        label: label.trim().into(),
        name: body[..open].trim().into(),
        args,
    })
}

pub fn execute(
    construction: &mut Construction,
    input: &str,
) -> Result<ObjectId, ConstructionError> {
    let command = parse(input)?;
    let args = &command.args;
    let point_id = |name: &str| {
        let object = construction
            .by_label(name)
            .ok_or_else(|| ConstructionError::UnknownReference(name.into()))?;
        if object.kind != MathType::Point2 {
            return Err(ConstructionError::WrongType {
                id: object.id,
                expected: MathType::Point2,
                actual: object.kind,
            });
        }
        Ok(object.id)
    };
    match (command.name.as_str(), args.len()) {
        ("Point", 2) => {
            if let (Ok(x), Ok(y)) = (args[0].parse::<f64>(), args[1].parse::<f64>()) {
                construction.add_point(&command.label, Point2 { x, y })
            } else {
                construction.add_point_from_expr(&command.label, &args[0], &args[1])
            }
        }
        ("Line" | "Segment" | "Ray", 2) => {
            let a = point_id(&args[0])?;
            let b = point_id(&args[1])?;
            let kind = match command.name.as_str() {
                "Line" => MathType::Line2,
                "Segment" => MathType::Segment2,
                _ => MathType::Ray2,
            };
            construction.add_two_point_geometry(&command.label, kind, a, b)
        }
        ("Circle", 2) => {
            let center = point_id(&args[0])?;
            if let Some(object) = construction.by_label(&args[1])
                && object.kind == MathType::Point2
            {
                return construction.add_circle_points(&command.label, &[center, object.id]);
            }
            construction.add_circle_radius(&command.label, center, &args[1])
        }
        ("Circle", 3) => construction.add_circle_points(
            &command.label,
            &[
                point_id(&args[0])?,
                point_id(&args[1])?,
                point_id(&args[2])?,
            ],
        ),
        ("Polygon", n) if n >= 3 => {
            let points = args
                .iter()
                .map(|name| point_id(name))
                .collect::<Result<Vec<_>, _>>()?;
            construction.add_polygon(&command.label, &points)
        }
        ("Intersect", 2) => {
            let resolve = |name: &str| {
                construction
                    .by_label(name)
                    .map(|o| o.id)
                    .ok_or_else(|| ConstructionError::UnknownReference(name.into()))
            };
            construction.add_intersections(&command.label, resolve(&args[0])?, resolve(&args[1])?)
        }
        _ => Err(ConstructionError::InvalidOperation(
            "unknown command or wrong argument count",
        )),
    }
}
