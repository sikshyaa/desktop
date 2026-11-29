//! Functions callable from pattern expressions.

use super::value::Value;
use crate::catalog;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Builtin {
    Upper,
    Lower,
    Trim,
    Title,
    Len,
    Int,
    Text,
    Major,
    Minor,
    IsNumber,
    IsInt,
    Replace,
    Contains,
    StartsWith,
    EndsWith,
    Default,
}

impl Builtin {
    pub const ALL: [Builtin; 16] = [
        Builtin::Upper,
        Builtin::Lower,
        Builtin::Trim,
        Builtin::Title,
        Builtin::Len,
        Builtin::Int,
        Builtin::Text,
        Builtin::Major,
        Builtin::Minor,
        Builtin::IsNumber,
        Builtin::IsInt,
        Builtin::Replace,
        Builtin::Contains,
        Builtin::StartsWith,
        Builtin::EndsWith,
        Builtin::Default,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Builtin::Upper => "upper",
            Builtin::Lower => "lower",
            Builtin::Trim => "trim",
            Builtin::Title => "title",
            Builtin::Len => "len",
            Builtin::Int => "int",
            Builtin::Text => "text",
            Builtin::Major => "major",
            Builtin::Minor => "minor",
            Builtin::IsNumber => "is_number",
            Builtin::IsInt => "is_int",
            Builtin::Replace => "replace",
            Builtin::Contains => "contains",
            Builtin::StartsWith => "starts_with",
            Builtin::EndsWith => "ends_with",
            Builtin::Default => "default",
        }
    }

    pub fn arity(self) -> usize {
        match self {
            Builtin::Replace => 3,
            Builtin::Contains | Builtin::StartsWith | Builtin::EndsWith | Builtin::Default => 2,
            _ => 1,
        }
    }

    pub fn from_name(name: &str) -> Option<Builtin> {
        Builtin::ALL.into_iter().find(|b| b.name() == name)
    }

    pub fn list() -> String {
        Builtin::ALL.map(Builtin::name).join(", ")
    }

    pub fn call(self, args: Vec<Value>) -> Result<Value, String> {
        let text = |i: usize| -> Result<String, String> {
            match &args[i] {
                Value::Str(s) => Ok(s.clone()),
                Value::Int(n) => Ok(n.to_string()),
                other => Err(format!(
                    "{}() expects text, got {}",
                    self.name(),
                    other.type_name()
                )),
            }
        };
        Ok(match self {
            Builtin::Upper => Value::Str(text(0)?.to_uppercase()),
            Builtin::Lower => Value::Str(text(0)?.to_lowercase()),
            Builtin::Trim => Value::Str(text(0)?.trim().to_string()),
            Builtin::Title => Value::Str(title_case(&text(0)?)),
            Builtin::Len => match &args[0] {
                Value::List(items) => Value::Int(items.len() as i64),
                _ => Value::Int(text(0)?.chars().count() as i64),
            },
            Builtin::Int => {
                let s = text(0)?;
                Value::Int(
                    catalog::parse_whole_number(&s)
                        .ok_or_else(|| format!("int(): {s:?} is not a whole number"))?,
                )
            }
            Builtin::Text => Value::Str(args[0].to_text()),
            Builtin::Major => {
                let s = text(0)?;
                let n = catalog::parse_lesson_number(&s)
                    .ok_or_else(|| format!("major(): {s:?} is not a number like 1.2"))?;
                Value::Int(n.floor() as i64)
            }
            Builtin::Minor => {
                let s = text(0)?;
                let (_, minor) = catalog::split_lesson_number(&s)
                    .ok_or_else(|| format!("minor(): {s:?} is not a number like 1.2"))?;
                Value::Int(minor)
            }
            Builtin::IsNumber => Value::Bool(catalog::parse_lesson_number(&text(0)?).is_some()),
            Builtin::IsInt => Value::Bool(catalog::parse_whole_number(&text(0)?).is_some()),
            Builtin::Replace => Value::Str(text(0)?.replace(&text(1)?, &text(2)?)),
            Builtin::Contains => Value::Bool(text(0)?.contains(&text(1)?)),
            Builtin::StartsWith => Value::Bool(text(0)?.starts_with(&text(1)?)),
            Builtin::EndsWith => Value::Bool(text(0)?.ends_with(&text(1)?)),
            Builtin::Default => {
                let mut args = args;
                let fallback = args.pop().expect("arity checked at compile time");
                let value = args.pop().expect("arity checked at compile time");
                if value.is_empty_text() {
                    fallback
                } else {
                    value
                }
            }
        })
    }
}

/// Upper-cases the first letter of every word and lower-cases the rest.
fn title_case(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut start = true;
    for c in s.chars() {
        if c.is_alphanumeric() {
            if start {
                out.extend(c.to_uppercase());
            } else {
                out.extend(c.to_lowercase());
            }
            start = false;
        } else {
            out.push(c);
            start = true;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &str) -> Value {
        Value::Str(v.into())
    }

    fn call(b: Builtin, args: Vec<Value>) -> Value {
        b.call(args).unwrap()
    }

    #[test]
    fn names_and_arity_round_trip() {
        for b in Builtin::ALL {
            assert_eq!(Builtin::from_name(b.name()), Some(b));
            assert!((1..=3).contains(&b.arity()));
        }
        assert_eq!(Builtin::from_name("nope"), None);
        assert!(Builtin::list().contains("starts_with"));
    }

    #[test]
    fn text_functions() {
        assert_eq!(call(Builtin::Upper, vec![s("old")]), s("OLD"));
        assert_eq!(call(Builtin::Lower, vec![s("OLD")]), s("old"));
        assert_eq!(call(Builtin::Trim, vec![s("  a ")]), s("a"));
        assert_eq!(
            call(Builtin::Title, vec![s("social STUDIES-two")]),
            s("Social Studies-Two")
        );
        assert_eq!(call(Builtin::Upper, vec![Value::Int(8)]), s("8"));
        assert_eq!(call(Builtin::Len, vec![s("नेपाली")]), Value::Int(6));
        assert_eq!(
            call(Builtin::Len, vec![Value::List(vec![Value::Int(1)])]),
            Value::Int(1)
        );
        assert_eq!(call(Builtin::Text, vec![Value::Int(9)]), s("9"));
        assert_eq!(
            call(Builtin::Replace, vec![s("a_b_c"), s("_"), s(" ")]),
            s("a b c")
        );
        assert_eq!(
            call(Builtin::Contains, vec![s("Mid-term"), s("-")]),
            Value::Bool(true)
        );
        assert_eq!(
            call(Builtin::StartsWith, vec![s("Class 8"), s("Class")]),
            Value::Bool(true)
        );
        assert_eq!(
            call(Builtin::EndsWith, vec![s("Class 8"), s("9")]),
            Value::Bool(false)
        );
    }

    #[test]
    fn number_functions() {
        assert_eq!(call(Builtin::Int, vec![s("+09")]), Value::Int(9));
        assert!(Builtin::Int.call(vec![s("nine")]).is_err());
        assert_eq!(call(Builtin::Major, vec![s("1.10")]), Value::Int(1));
        assert_eq!(call(Builtin::Major, vec![s("1e1")]), Value::Int(10));
        assert!(Builtin::Major.call(vec![s("x")]).is_err());
        assert_eq!(call(Builtin::Minor, vec![s("1.10")]), Value::Int(10));
        assert_eq!(call(Builtin::Minor, vec![s("3")]), Value::Int(0));
        assert!(Builtin::Minor.call(vec![s("1.x")]).is_err());
        assert_eq!(call(Builtin::IsNumber, vec![s("2.1")]), Value::Bool(true));
        assert_eq!(call(Builtin::IsNumber, vec![s("NaN")]), Value::Bool(false));
        assert_eq!(call(Builtin::IsInt, vec![s("8")]), Value::Bool(true));
        assert_eq!(call(Builtin::IsInt, vec![s("8.1")]), Value::Bool(false));
    }

    #[test]
    fn default_picks_fallback_for_empty_text() {
        assert_eq!(call(Builtin::Default, vec![s(""), s("NEW")]), s("NEW"));
        assert_eq!(call(Builtin::Default, vec![s("OLD"), s("NEW")]), s("OLD"));
        assert_eq!(
            call(Builtin::Default, vec![Value::Int(0), s("x")]),
            Value::Int(0)
        );
    }

    #[test]
    fn type_errors_name_the_function() {
        let e = Builtin::Upper.call(vec![Value::Bool(true)]).unwrap_err();
        assert_eq!(e, "upper() expects text, got true/false");
    }
}
