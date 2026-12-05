//! Small scalar expression language. This is not yet the full GeoGebra syntax.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    Syntax {
        offset: usize,
        message: &'static str,
    },
    UnknownVariable(String),
    UnknownFunction(String),
    MissingObject(u64),
    WrongObjectType(u64),
    UndefinedObject(u64),
    DivisionByZero,
    Domain,
    NonFinite,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Number(f64),
    Variable(String),
    Neg(Box<Expr>),
    Binary {
        op: BinaryOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
    Call {
        name: String,
        arg: Box<Expr>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
}

#[derive(Debug, Clone, PartialEq)]
enum Kind {
    Number(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    LParen,
    RParen,
    End,
}

#[derive(Debug, Clone)]
struct Token {
    kind: Kind,
    offset: usize,
}

fn tokenize(src: &str) -> Result<Vec<Token>, Error> {
    let bytes = src.as_bytes();
    let mut pos = 0;
    let mut out = Vec::new();
    while pos < bytes.len() {
        if bytes[pos].is_ascii_whitespace() {
            pos += 1;
            continue;
        }
        let start = pos;
        let kind = match bytes[pos] {
            b'+' => {
                pos += 1;
                Kind::Plus
            }
            b'-' => {
                pos += 1;
                Kind::Minus
            }
            b'*' => {
                pos += 1;
                Kind::Star
            }
            b'/' => {
                pos += 1;
                Kind::Slash
            }
            b'^' => {
                pos += 1;
                Kind::Caret
            }
            b'(' => {
                pos += 1;
                Kind::LParen
            }
            b')' => {
                pos += 1;
                Kind::RParen
            }
            b'0'..=b'9' | b'.' => {
                let mut digits = 0;
                while pos < bytes.len() && bytes[pos].is_ascii_digit() {
                    pos += 1;
                    digits += 1;
                }
                if pos < bytes.len() && bytes[pos] == b'.' {
                    pos += 1;
                    while pos < bytes.len() && bytes[pos].is_ascii_digit() {
                        pos += 1;
                        digits += 1;
                    }
                }
                if digits == 0 {
                    return Err(Error::Syntax {
                        offset: start,
                        message: "expected digit",
                    });
                }
                let exponent_end = if pos < bytes.len() && matches!(bytes[pos], b'e' | b'E') {
                    let mut end = pos + 1;
                    if end < bytes.len() && matches!(bytes[end], b'+' | b'-') {
                        end += 1;
                    }
                    let digits_start = end;
                    while end < bytes.len() && bytes[end].is_ascii_digit() {
                        end += 1;
                    }
                    (end > digits_start).then_some(end)
                } else {
                    None
                };
                if let Some(end) = exponent_end {
                    pos = end;
                }
                let value = src[start..pos].parse::<f64>().map_err(|_| Error::Syntax {
                    offset: start,
                    message: "invalid number",
                })?;
                if !value.is_finite() {
                    return Err(Error::NonFinite);
                }
                Kind::Number(value)
            }
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                pos += 1;
                while pos < bytes.len()
                    && (bytes[pos].is_ascii_alphanumeric() || bytes[pos] == b'_')
                {
                    pos += 1;
                }
                Kind::Ident(src[start..pos].to_string())
            }
            _ => {
                return Err(Error::Syntax {
                    offset: start,
                    message: "invalid character",
                });
            }
        };
        out.push(Token {
            kind,
            offset: start,
        });
    }
    out.push(Token {
        kind: Kind::End,
        offset: pos,
    });
    Ok(out)
}

struct Parser {
    tokens: Vec<Token>,
    index: usize,
}

impl Parser {
    fn peek(&self) -> &Kind {
        &self.tokens[self.index].kind
    }
    fn bump(&mut self) -> Kind {
        let kind = self.tokens[self.index].kind.clone();
        self.index += 1;
        kind
    }
    fn err(&self, message: &'static str) -> Error {
        Error::Syntax {
            offset: self.tokens[self.index].offset,
            message,
        }
    }

    fn expr(&mut self, min_bp: u8) -> Result<Expr, Error> {
        let mut lhs = match self.bump() {
            Kind::Number(n) => Expr::Number(n),
            Kind::Ident(name) => {
                if matches!(self.peek(), Kind::LParen) {
                    self.bump();
                    let arg = self.expr(0)?;
                    if !matches!(self.peek(), Kind::RParen) {
                        return Err(self.err("expected ')'"));
                    }
                    self.bump();
                    Expr::Call {
                        name,
                        arg: Box::new(arg),
                    }
                } else {
                    Expr::Variable(name)
                }
            }
            Kind::Minus => Expr::Neg(Box::new(self.expr(5)?)),
            Kind::Plus => self.expr(5)?,
            Kind::LParen => {
                let expr = self.expr(0)?;
                if !matches!(self.peek(), Kind::RParen) {
                    return Err(self.err("expected ')'"));
                }
                self.bump();
                expr
            }
            _ => {
                return Err(Error::Syntax {
                    offset: self.tokens[self.index - 1].offset,
                    message: "expected expression",
                });
            }
        };

        loop {
            let (op, left_bp, right_bp, implicit) = match self.peek() {
                Kind::Plus => (BinaryOp::Add, 1, 2, false),
                Kind::Minus => (BinaryOp::Sub, 1, 2, false),
                Kind::Star => (BinaryOp::Mul, 3, 4, false),
                Kind::Slash => (BinaryOp::Div, 3, 4, false),
                Kind::Caret => (BinaryOp::Pow, 7, 7, false),
                Kind::Number(_) | Kind::Ident(_) | Kind::LParen => (BinaryOp::Mul, 3, 4, true),
                _ => break,
            };
            if left_bp < min_bp {
                break;
            }
            if !implicit {
                self.bump();
            }
            let rhs = self.expr(right_bp)?;
            lhs = Expr::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }
}

pub(crate) fn is_function(name: &str) -> bool {
    matches!(
        name,
        "sin" | "cos" | "tan" | "sqrt" | "log" | "ln" | "exp" | "abs"
    )
}

pub fn parse(src: &str) -> Result<Expr, Error> {
    let mut parser = Parser {
        tokens: tokenize(src)?,
        index: 0,
    };
    let expression = parser.expr(0)?;
    if !matches!(parser.peek(), Kind::End) {
        return Err(parser.err("unexpected token"));
    }
    Ok(expression)
}

impl Expr {
    pub fn evaluate(&self, variables: &HashMap<String, f64>) -> Result<f64, Error> {
        let value = match self {
            Expr::Number(n) => *n,
            Expr::Variable(name) => match name.as_str() {
                "pi" => std::f64::consts::PI,
                "e" => std::f64::consts::E,
                _ => *variables
                    .get(name)
                    .ok_or_else(|| Error::UnknownVariable(name.clone()))?,
            },
            Expr::Neg(expr) => -expr.evaluate(variables)?,
            Expr::Binary { op, lhs, rhs } => {
                let a = lhs.evaluate(variables)?;
                let b = rhs.evaluate(variables)?;
                return eval_binary(*op, a, b);
            }
            Expr::Call { name, arg } => {
                let x = arg.evaluate(variables)?;
                return eval_function(name, x);
            }
        };
        if value.is_nan() {
            Err(Error::Domain)
        } else if !value.is_finite() {
            Err(Error::NonFinite)
        } else {
            Ok(value)
        }
    }
}

pub(crate) fn finite(value: f64) -> Result<f64, Error> {
    if value.is_nan() {
        Err(Error::Domain)
    } else if !value.is_finite() {
        Err(Error::NonFinite)
    } else {
        Ok(value)
    }
}

pub(crate) fn eval_binary(op: BinaryOp, a: f64, b: f64) -> Result<f64, Error> {
    finite(a)?;
    finite(b)?;
    let value = match op {
        BinaryOp::Add => a + b,
        BinaryOp::Sub => a - b,
        BinaryOp::Mul => a * b,
        BinaryOp::Div => {
            if b == 0.0 {
                return Err(Error::DivisionByZero);
            }
            a / b
        }
        BinaryOp::Pow => a.powf(b),
    };
    finite(value)
}

pub(crate) fn eval_function(name: &str, x: f64) -> Result<f64, Error> {
    finite(x)?;
    let value = match name {
        "sin" => x.sin(),
        "cos" => x.cos(),
        "tan" => x.tan(),
        "sqrt" => x.sqrt(),
        "log" => x.log10(),
        "ln" => x.ln(),
        "exp" => x.exp(),
        "abs" => x.abs(),
        _ => return Err(Error::UnknownFunction(name.to_owned())),
    };
    finite(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval(src: &str, x: f64) -> Result<f64, Error> {
        parse(src)?.evaluate(&HashMap::from([("x".to_string(), x)]))
    }

    #[test]
    fn precedence_and_functions() {
        assert_eq!(eval("2+3*4", 0.0), Ok(14.0));
        assert_eq!(eval("-2^2", 0.0), Ok(-4.0));
        assert_eq!(eval("2^3^2", 0.0), Ok(512.0));
        assert_eq!(eval("2x+3", 4.0), Ok(11.0));
        assert_eq!(eval("x^2", 3.0), Ok(9.0));
        assert!((eval("sin(pi/2)+cos(0)", 0.0).unwrap() - 2.0).abs() < 1e-12);
        assert_eq!(eval("sqrt(9)+log(100)+ln(e)", 0.0), Ok(6.0));
        assert_eq!(eval("2e", 0.0), Ok(2.0 * std::f64::consts::E));
        assert_eq!(eval("2e3", 0.0), Ok(2000.0));
    }

    #[test]
    fn explicit_failures() {
        assert_eq!(eval("1/0", 0.0), Err(Error::DivisionByZero));
        assert_eq!(eval("sqrt(-1)", 0.0), Err(Error::Domain));
        assert_eq!(eval("log(0)", 0.0), Err(Error::NonFinite));
        assert_eq!(
            eval("unknown+1", 0.0),
            Err(Error::UnknownVariable("unknown".into()))
        );
        assert!(matches!(parse("2+"), Err(Error::Syntax { .. })));
        assert!(matches!(parse("sin(2"), Err(Error::Syntax { .. })));
        assert!(matches!(parse("2e+"), Err(Error::Syntax { .. })));
        assert_eq!(eval("1e308*1e308", 0.0), Err(Error::NonFinite));
    }
}
