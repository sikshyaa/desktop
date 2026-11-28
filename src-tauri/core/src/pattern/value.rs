//! Runtime values of the expression language.

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Str(String),
    Int(i64),
    Bool(bool),
    List(Vec<Value>),
}

impl Value {
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Str(_) => "text",
            Value::Int(_) => "number",
            Value::Bool(_) => "true/false",
            Value::List(_) => "list",
        }
    }

    /// Text form of a value, for fields and string interpolation.
    pub fn to_text(&self) -> String {
        self.to_string()
    }

    pub fn is_empty_text(&self) -> bool {
        matches!(self, Value::Str(s) if s.is_empty())
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Str(s) => f.write_str(s),
            Value::Int(n) => write!(f, "{n}"),
            Value::Bool(b) => write!(f, "{b}"),
            Value::List(items) => {
                f.write_str("[")?;
                for (i, v) in items.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    match v {
                        Value::Str(s) => write!(f, "{s:?}")?,
                        other => write!(f, "{other}")?,
                    }
                }
                f.write_str("]")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_and_type_names() {
        let list = Value::List(vec![
            Value::Str("a".into()),
            Value::Int(1),
            Value::Bool(true),
        ]);
        assert_eq!(list.to_text(), "[\"a\", 1, true]");
        assert_eq!(list.type_name(), "list");
        assert_eq!(Value::Str("x".into()).type_name(), "text");
        assert_eq!(Value::Int(3).type_name(), "number");
        assert_eq!(Value::Bool(false).type_name(), "true/false");
        assert!(Value::Str(String::new()).is_empty_text());
        assert!(!Value::Int(0).is_empty_text());
    }
}
