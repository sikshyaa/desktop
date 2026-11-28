//! The Sikshyaa pattern language: user-written programs that turn video file
//! names into lessons.
//!
//! A pattern is a few lines of code stored on a [`Source`](crate::Source):
//!
//! ```text
//! # Grade 8 science videos: "Class 8 - Science - 2.1 Light.mp4"
//! extensions "mp4", "m4v"
//! match "Class {class} - {subject} - {lesson} {lesson_title}"
//! let chapter_title = "Chapter {chapter}"
//! warn "no lesson title" when lesson_title == ""
//! ```
//!
//! * `extensions` lists the file types to read (default `"mp4"`).
//! * `match` describes the file name (without extension). Several `match`
//!   lines are tried in order; the first that fits wins. See
//!   [`template`] for the template syntax.
//! * After a match, `let`, `warn` and `reject` run top to bottom. Each may end
//!   with `when <condition>`. `let` sets a field, `warn` keeps the lesson but
//!   reports a message, `reject` skips the file with a message.
//!
//! Fields form a fixed lexicon: `teacher`, `class`, `subject`, `syllabus`,
//! `chapter`, `chapter_title`, `lesson`, `lesson_title` and the scratch field
//! `rest`. Captured `class` and `chapter` must be whole numbers and `lesson`
//! a number like `1.2`; otherwise that `match` does not fit. When `chapter`
//! is not set it is the whole part of `lesson`. `class` and `subject` are
//! required; `syllabus` must end up `OLD`, `NEW` or empty.

pub mod ast;
pub mod builtins;
mod lexer;
mod parser;
pub mod presets;
pub mod template;
pub mod value;

use std::fmt;

use ast::{Action, BinOp, Expr, Field, Part, Program, UnOp};
use serde::Serialize;
use value::Value;

use crate::catalog::{self, Entry, Syllabus};

/// A compile error, with the 1-based line and column it refers to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PatternError {
    pub line: usize,
    pub column: usize,
    pub message: String,
}

impl PatternError {
    pub fn new(line: usize, column: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            column,
            message: message.into(),
        }
    }
}

impl fmt::Display for PatternError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "line {}, column {}: {}",
            self.line, self.column, self.message
        )
    }
}

impl std::error::Error for PatternError {}

/// Why a file name was not turned into a lesson.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rejection {
    /// The file's extension is not one the pattern reads.
    NotVideo,
    /// The name did not fit, a `reject` fired, or a rule failed.
    Skipped(String),
}

impl fmt::Display for Rejection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Rejection::NotVideo => f.write_str("not a video file this pattern reads"),
            Rejection::Skipped(m) => f.write_str(m),
        }
    }
}

/// A compiled pattern program.
#[derive(Debug, Clone)]
pub struct Pattern {
    program: Program,
}

const REQUIRED: [Field; 2] = [Field::Class, Field::Subject];

impl Pattern {
    /// Compiles pattern source code.
    pub fn compile(source: &str) -> Result<Pattern, PatternError> {
        let mut program = parser::parse(lexer::lex(source)?)?;
        if program.templates.is_empty() {
            return Err(PatternError::new(
                1,
                1,
                "a pattern needs at least one `match \"...\"` line describing the file names",
            ));
        }
        for field in REQUIRED {
            let always_set = program
                .rules
                .iter()
                .any(|r| r.when.is_none() && matches!(&r.action, Action::Let(f, _) if *f == field));
            if always_set {
                continue;
            }
            for t in &program.templates {
                if !t.always_captured().contains(&field) {
                    return Err(PatternError::new(
                        1,
                        1,
                        format!(
                            "`{}` is required: capture {{{}}} in every match (outside [optional] parts) or set it with `let {} = ...`; it is missing from \"{}\"",
                            field.name(),
                            field.name(),
                            field.name(),
                            t.source()
                        ),
                    ));
                }
            }
        }
        if program.extensions.is_empty() {
            program.extensions.push("mp4".to_string());
        }
        Ok(Pattern { program })
    }

    /// The file extensions this pattern reads, lower case without a dot.
    pub fn extensions(&self) -> &[String] {
        &self.program.extensions
    }

    /// The `match` templates as written.
    pub fn templates(&self) -> Vec<&str> {
        self.program.templates.iter().map(|t| t.source()).collect()
    }

    /// Whether the pattern reads files with this name's extension.
    pub fn is_video(&self, file_name: &str) -> bool {
        catalog::split_file_name(file_name).is_some_and(|(_, ext)| {
            self.program
                .extensions
                .iter()
                .any(|e| e.eq_ignore_ascii_case(ext))
        })
    }

    /// Runs the pattern on a file name. Only the base name is read.
    pub fn parse(&self, file_name: &str) -> Result<Entry, Rejection> {
        if !self.is_video(file_name) {
            return Err(Rejection::NotVideo);
        }
        let (stem, _) = catalog::split_file_name(file_name).ok_or(Rejection::NotVideo)?;

        let mut last_error = None;
        for template in &self.program.templates {
            for alt in 0..template.alternative_count() {
                let Some(caps) = template.match_alternative(alt, stem) else {
                    continue;
                };
                match typed_env(caps) {
                    Ok(env) => return self.run(env),
                    Err(e) => last_error = Some(e),
                }
            }
        }
        Err(Rejection::Skipped(last_error.unwrap_or_else(|| {
            let templates = self.templates();
            if templates.len() == 1 {
                format!("name does not match \"{}\"", templates[0])
            } else {
                format!(
                    "name does not match any of: {}",
                    templates
                        .iter()
                        .map(|t| format!("\"{t}\""))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
        })))
    }

    fn run(&self, mut env: Env) -> Result<Entry, Rejection> {
        let mut warnings = Vec::new();
        for rule in &self.program.rules {
            let fail = |e: String| Rejection::Skipped(format!("pattern line {}: {e}", rule.line));
            if let Some(cond) = &rule.when {
                match eval(cond, &env).map_err(fail)? {
                    Value::Bool(true) => {}
                    Value::Bool(false) => continue,
                    other => {
                        return Err(fail(format!(
                            "`when` needs true or false, got {} {:?}",
                            other.type_name(),
                            other.to_text()
                        )));
                    }
                }
            }
            match &rule.action {
                Action::Let(field, expr) => {
                    env[field.index()] = Some(eval(expr, &env).map_err(fail)?)
                }
                Action::Warn(expr) => warnings.push(eval(expr, &env).map_err(fail)?.to_text()),
                Action::Reject(expr) => {
                    return Err(Rejection::Skipped(
                        eval(expr, &env).map_err(fail)?.to_text(),
                    ));
                }
            }
        }
        finish(env, warnings).map_err(Rejection::Skipped)
    }
}

type Env = [Option<Value>; 9];

/// Converts captured text into typed field values. Fails (so the next
/// alternative is tried) when a number field does not hold a number.
fn typed_env(caps: template::Captures) -> Result<Env, String> {
    let mut env: Env = Default::default();
    for (field, text) in caps {
        let value = match field {
            Field::Class | Field::Chapter => match catalog::parse_whole_number(&text) {
                Some(n) if n >= 0 && n <= u32::MAX as i64 => Value::Int(n),
                _ => return Err(format!("{} {text:?} is not a whole number", field.name())),
            },
            Field::Lesson => {
                if catalog::parse_lesson_number(&text).is_none() {
                    return Err(format!("lesson number {text:?} is not a number like 1.2"));
                }
                Value::Str(text)
            }
            _ => Value::Str(text),
        };
        env[field.index()] = Some(value);
    }
    // `chapter` defaults to the whole part of the lesson number, so rules
    // can already read it.
    if env[Field::Chapter.index()].is_none()
        && let Some(Value::Str(lesson)) = &env[Field::Lesson.index()]
    {
        let n = catalog::parse_lesson_number(lesson).expect("validated above");
        env[Field::Chapter.index()] = Some(Value::Int(n.floor() as i64));
    }
    Ok(env)
}

fn read(env: &Env, f: Field) -> Value {
    env[f.index()]
        .clone()
        .unwrap_or_else(|| Value::Str(String::new()))
}

/// Turns the final field values into an [`Entry`].
fn finish(env: Env, warnings: Vec<String>) -> Result<Entry, String> {
    let text = |f: Field| -> Result<String, String> {
        match read(&env, f) {
            Value::Str(s) => Ok(s),
            Value::Int(n) => Ok(n.to_string()),
            other => Err(format!(
                "{} must be text, got {} {}",
                f.name(),
                other.type_name(),
                other.to_text()
            )),
        }
    };
    let number = |f: Field| -> Result<Option<u32>, String> {
        let raw = text(f)?;
        if raw.is_empty() {
            return Ok(None);
        }
        catalog::parse_whole_number(&raw)
            .and_then(|n| u32::try_from(n).ok())
            .map(Some)
            .ok_or_else(|| format!("{} {raw:?} is not a whole number", f.name()))
    };

    let class = number(Field::Class)?.ok_or("class was not set")?;
    if env[Field::Subject.index()].is_none() {
        return Err("subject was not set".into());
    }
    let lesson = text(Field::Lesson)?;
    if !lesson.is_empty() && catalog::parse_lesson_number(&lesson).is_none() {
        return Err(format!("lesson number {lesson:?} is not a number like 1.2"));
    }
    let chapter = match number(Field::Chapter)? {
        Some(n) => n,
        None => catalog::parse_lesson_number(&lesson).map_or(0, |n| n.floor() as u32),
    };
    let raw_syllabus = text(Field::Syllabus)?;
    let syllabus = Syllabus::from_field(&raw_syllabus)
        .ok_or_else(|| format!("syllabus {raw_syllabus:?} must be OLD or NEW"))?;

    Ok(Entry {
        teacher: text(Field::Teacher)?,
        lesson,
        chapter,
        chapter_title: text(Field::ChapterTitle)?,
        lesson_title: text(Field::LessonTitle)?,
        subject: text(Field::Subject)?,
        syllabus,
        class,
        warnings,
    })
}

fn eval(expr: &Expr, env: &Env) -> Result<Value, String> {
    Ok(match expr {
        Expr::Int(n) => Value::Int(*n),
        Expr::Bool(b) => Value::Bool(*b),
        Expr::Field(f) => read(env, *f),
        Expr::Str(parts) => {
            let mut s = String::new();
            for p in parts {
                match p {
                    Part::Text(t) => s.push_str(t),
                    Part::Field(f) => s.push_str(&read(env, *f).to_text()),
                }
            }
            Value::Str(s)
        }
        Expr::List(items) => Value::List(
            items
                .iter()
                .map(|e| eval(e, env))
                .collect::<Result<_, _>>()?,
        ),
        Expr::Call(b, args) => b.call(
            args.iter()
                .map(|e| eval(e, env))
                .collect::<Result<_, _>>()?,
        )?,
        Expr::Unary(op, e) => match (op, eval(e, env)?) {
            (UnOp::Not, Value::Bool(b)) => Value::Bool(!b),
            (UnOp::Neg, Value::Int(n)) => Value::Int(n.checked_neg().ok_or("number overflow")?),
            (UnOp::Not, v) => {
                return Err(format!("`not` needs true or false, got {}", v.type_name()));
            }
            (UnOp::Neg, v) => return Err(format!("`-` needs a number, got {}", v.type_name())),
        },
        Expr::Binary(BinOp::And, l, r) => {
            Value::Bool(truth("and", eval(l, env)?)? && truth("and", eval(r, env)?)?)
        }
        Expr::Binary(BinOp::Or, l, r) => {
            Value::Bool(truth("or", eval(l, env)?)? || truth("or", eval(r, env)?)?)
        }
        Expr::Binary(op, l, r) => binary(*op, eval(l, env)?, eval(r, env)?)?,
    })
}

fn truth(op: &str, v: Value) -> Result<bool, String> {
    match v {
        Value::Bool(b) => Ok(b),
        other => Err(format!(
            "`{op}` needs true or false, got {}",
            other.type_name()
        )),
    }
}

fn binary(op: BinOp, l: Value, r: Value) -> Result<Value, String> {
    use std::cmp::Ordering;
    let order = |l: &Value, r: &Value| -> Result<Ordering, String> {
        match (l, r) {
            (Value::Int(a), Value::Int(b)) => Ok(a.cmp(b)),
            (Value::Str(a), Value::Str(b)) => Ok(a.cmp(b)),
            _ => Err(format!(
                "cannot compare {} with {}",
                l.type_name(),
                r.type_name()
            )),
        }
    };
    let ints = |l: &Value, r: &Value| -> Result<(i64, i64), String> {
        match (l, r) {
            (Value::Int(a), Value::Int(b)) => Ok((*a, *b)),
            _ => Err(format!(
                "arithmetic needs numbers, got {} and {}",
                l.type_name(),
                r.type_name()
            )),
        }
    };
    Ok(match op {
        BinOp::Eq => Value::Bool(l == r),
        BinOp::Ne => Value::Bool(l != r),
        BinOp::Lt => Value::Bool(order(&l, &r)?.is_lt()),
        BinOp::Le => Value::Bool(order(&l, &r)?.is_le()),
        BinOp::Gt => Value::Bool(order(&l, &r)?.is_gt()),
        BinOp::Ge => Value::Bool(order(&l, &r)?.is_ge()),
        BinOp::In => match (&l, &r) {
            (_, Value::List(items)) => Value::Bool(items.contains(&l)),
            (Value::Str(needle), Value::Str(hay)) => Value::Bool(hay.contains(needle.as_str())),
            _ => {
                return Err(format!(
                    "`in` needs a list or text on the right, got {}",
                    r.type_name()
                ));
            }
        },
        BinOp::Add => match (&l, &r) {
            (Value::Int(a), Value::Int(b)) => {
                Value::Int(a.checked_add(*b).ok_or("number overflow")?)
            }
            (Value::Str(_), _) | (_, Value::Str(_)) => Value::Str(format!("{l}{r}")),
            _ => {
                return Err(format!(
                    "cannot add {} and {}",
                    l.type_name(),
                    r.type_name()
                ));
            }
        },
        BinOp::Sub => {
            let (a, b) = ints(&l, &r)?;
            Value::Int(a.checked_sub(b).ok_or("number overflow")?)
        }
        BinOp::Mul => {
            let (a, b) = ints(&l, &r)?;
            Value::Int(a.checked_mul(b).ok_or("number overflow")?)
        }
        BinOp::Div | BinOp::Rem => {
            let (a, b) = ints(&l, &r)?;
            if b == 0 {
                return Err("division by zero".into());
            }
            let v = if op == BinOp::Div {
                a.checked_div(b)
            } else {
                a.checked_rem(b)
            };
            Value::Int(v.ok_or("number overflow")?)
        }
        BinOp::And | BinOp::Or => unreachable!("handled with short-circuiting in eval"),
    })
}

#[cfg(test)]
mod tests;
