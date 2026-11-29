//! Syntax tree of a compiled pattern program.

use super::template::Template;

/// The fixed lexicon of fields every pattern speaks.
///
/// Patterns can capture these from a file name and read or assign them in
/// expressions. The app knows how to turn them into a lesson; anything else
/// in a file name is ignored (`{_}`) or kept in the scratch field `rest`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Field {
    Teacher,
    Class,
    Subject,
    Syllabus,
    Chapter,
    ChapterTitle,
    Lesson,
    LessonTitle,
    Rest,
}

impl Field {
    pub const ALL: [Field; 9] = [
        Field::Teacher,
        Field::Class,
        Field::Subject,
        Field::Syllabus,
        Field::Chapter,
        Field::ChapterTitle,
        Field::Lesson,
        Field::LessonTitle,
        Field::Rest,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Field::Teacher => "teacher",
            Field::Class => "class",
            Field::Subject => "subject",
            Field::Syllabus => "syllabus",
            Field::Chapter => "chapter",
            Field::ChapterTitle => "chapter_title",
            Field::Lesson => "lesson",
            Field::LessonTitle => "lesson_title",
            Field::Rest => "rest",
        }
    }

    pub fn from_name(name: &str) -> Option<Field> {
        Field::ALL.into_iter().find(|f| f.name() == name)
    }

    pub fn index(self) -> usize {
        self as usize
    }

    /// Comma separated list of every field name, for error messages.
    pub fn list() -> String {
        Field::ALL.map(Field::name).join(", ")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Or,
    And,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    In,
    Add,
    Sub,
    Mul,
    Div,
    Rem,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    Not,
    Neg,
}

/// One piece of an interpolated string: `"Class {class}"`.
#[derive(Debug, Clone, PartialEq)]
pub enum Part {
    Text(String),
    Field(Field),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Str(Vec<Part>),
    Int(i64),
    Bool(bool),
    Field(Field),
    List(Vec<Expr>),
    Unary(UnOp, Box<Expr>),
    Binary(BinOp, Box<Expr>, Box<Expr>),
    Call(super::builtins::Builtin, Vec<Expr>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Let(Field, Expr),
    Warn(Expr),
    Reject(Expr),
}

/// A statement that runs after a file name matched, in source order.
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub line: usize,
    pub action: Action,
    pub when: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub extensions: Vec<String>,
    pub templates: Vec<Template>,
    pub rules: Vec<Rule>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_names_round_trip() {
        for f in Field::ALL {
            assert_eq!(Field::from_name(f.name()), Some(f));
            assert_eq!(Field::ALL[f.index()], f);
        }
        assert_eq!(Field::from_name("grade"), None);
        assert!(Field::list().starts_with("teacher, class, subject"));
    }
}
