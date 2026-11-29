//! `match` templates: the shape of a file name.
//!
//! A template is literal text with captures and optional groups:
//!
//! ```text
//! {teacher} - {lesson} - {chapter_title} - {lesson_title}[ - {rest}]
//! ```
//!
//! * `{field}` captures text into one of the lexicon's fields; `{_}` captures
//!   and throws the text away.
//! * `[ ... ]` is optional. A template with optional groups is tried with the
//!   group first, then without it.
//! * Whitespace in literal text matches one or more whitespace characters,
//!   and letters match regardless of case.
//! * `{{` and `}}` stand for literal braces, `{[}` and `{]}` for literal
//!   brackets.
//!
//! Matching works like splitting a string: a capture takes everything up to
//! the *first* place the literal text after it appears, and a capture at the
//! end takes the rest. There is no backtracking inside a template, which
//! keeps results predictable: if the pieces do not fit, the next alternative
//! (or the next `match`) is tried. Captured text is trimmed.

use super::PatternError;
use super::ast::Field;

/// Maximum number of `[...]` groups in one template; each doubles the work.
pub const MAX_OPTIONAL_GROUPS: usize = 6;

#[derive(Debug, Clone, PartialEq)]
enum LitTok {
    Ws,
    Ch(char),
}

#[derive(Debug, Clone, PartialEq)]
struct Literal(Vec<LitTok>);

impl Literal {
    fn new(text: &str) -> Literal {
        let mut toks = Vec::new();
        for c in text.chars() {
            if c.is_whitespace() {
                if toks.last() != Some(&LitTok::Ws) {
                    toks.push(LitTok::Ws);
                }
            } else {
                toks.push(LitTok::Ch(c));
            }
        }
        Literal(toks)
    }

    /// Matches the literal at `pos`, returning where it ends.
    fn match_at(&self, hay: &[char], mut pos: usize) -> Option<usize> {
        for t in &self.0 {
            match t {
                LitTok::Ws => {
                    if !hay.get(pos)?.is_whitespace() {
                        return None;
                    }
                    while hay.get(pos).is_some_and(|c| c.is_whitespace()) {
                        pos += 1;
                    }
                }
                LitTok::Ch(c) => {
                    if !same_letter(*c, *hay.get(pos)?) {
                        return None;
                    }
                    pos += 1;
                }
            }
        }
        Some(pos)
    }

    /// Finds the first place at or after `from` where the literal matches.
    fn find_from(&self, hay: &[char], from: usize) -> Option<usize> {
        (from..=hay.len()).find(|&s| self.match_at(hay, s).is_some())
    }
}

fn same_letter(a: char, b: char) -> bool {
    a == b || a.to_lowercase().eq(b.to_lowercase())
}

#[derive(Debug, Clone, PartialEq)]
enum Seg {
    Lit(Literal),
    /// `None` is the discard capture `{_}`.
    Cap(Option<Field>),
}

#[derive(Debug, Clone, PartialEq)]
enum Node {
    Text(String),
    Cap(Option<Field>),
    Opt(Vec<Node>),
}

/// A compiled `match` template.
#[derive(Debug, Clone, PartialEq)]
pub struct Template {
    source: String,
    alternatives: Vec<Vec<Seg>>,
}

/// Text captured by one alternative: `(field, trimmed text)`.
pub type Captures = Vec<(Field, String)>;

impl Template {
    /// Parses template text. `line`/`col` locate the string in the program,
    /// for error messages.
    pub fn parse(text: &str, line: usize, col: usize) -> Result<Template, PatternError> {
        let chars: Vec<char> = text.chars().collect();
        let err = |offset: usize, msg: String| PatternError::new(line, col + 1 + offset, msg);

        // Parse into a tree of text, captures and optional groups.
        let mut stack: Vec<(usize, Vec<Node>)> = vec![(0, Vec::new())];
        let mut text_buf = String::new();
        let mut groups = 0;
        let mut i = 0;
        let flush = |buf: &mut String, nodes: &mut Vec<Node>| {
            if !buf.is_empty() {
                nodes.push(Node::Text(std::mem::take(buf)));
            }
        };
        while i < chars.len() {
            let c = chars[i];
            let next = chars.get(i + 1).copied();
            match c {
                '{' | '}' if next == Some(c) => {
                    text_buf.push(c);
                    i += 2;
                    continue;
                }
                '{' => {
                    let close = chars[i..]
                        .iter()
                        .position(|&c| c == '}')
                        .ok_or_else(|| err(i, "`{` is never closed with `}`".into()))?;
                    let name: String = chars[i + 1..i + close].iter().collect();
                    let name = name.trim();
                    if name == "[" || name == "]" {
                        text_buf.push_str(name);
                        i += close + 1;
                        continue;
                    }
                    let field = if name == "_" {
                        None
                    } else {
                        Some(Field::from_name(name).ok_or_else(|| {
                            err(
                                i,
                                format!("unknown field `{name}` in template; use one of: {}, or _ to ignore text", Field::list()),
                            )
                        })?)
                    };
                    let nodes = &mut stack.last_mut().expect("stack is never empty").1;
                    flush(&mut text_buf, nodes);
                    nodes.push(Node::Cap(field));
                    i += close + 1;
                    continue;
                }
                '}' => {
                    return Err(err(
                        i,
                        "`}` without a matching `{`; write `}}` for a literal brace".into(),
                    ));
                }
                '[' => {
                    groups += 1;
                    if groups > MAX_OPTIONAL_GROUPS {
                        return Err(err(
                            i,
                            format!(
                                "too many optional groups (the limit is {MAX_OPTIONAL_GROUPS})"
                            ),
                        ));
                    }
                    let nodes = &mut stack.last_mut().expect("stack is never empty").1;
                    flush(&mut text_buf, nodes);
                    stack.push((i, Vec::new()));
                }
                ']' => {
                    if stack.len() == 1 {
                        return Err(err(
                            i,
                            "`]` without a matching `[`; write `{]}` for a literal bracket".into(),
                        ));
                    }
                    let (_, mut nodes) = stack.pop().expect("checked above");
                    flush(&mut text_buf, &mut nodes);
                    if nodes.is_empty() {
                        return Err(err(i, "empty optional group `[]`".into()));
                    }
                    stack
                        .last_mut()
                        .expect("stack is never empty")
                        .1
                        .push(Node::Opt(nodes));
                }
                c => text_buf.push(c),
            }
            i += 1;
        }
        if stack.len() > 1 {
            return Err(err(
                stack[stack.len() - 1].0,
                "`[` is never closed with `]`".into(),
            ));
        }
        let (_, mut root) = stack.pop().expect("stack is never empty");
        flush(&mut text_buf, &mut root);
        if root.is_empty() {
            return Err(err(0, "template is empty".into()));
        }

        let mut alternatives = Vec::new();
        for flat in expand(&root) {
            let segs = merge(flat);
            if segs.is_empty() {
                continue;
            }
            check_alternative(&segs).map_err(|m| err(0, m))?;
            alternatives.push(segs);
        }
        if alternatives.is_empty() {
            return Err(err(0, "template is empty".into()));
        }
        Ok(Template {
            source: text.to_string(),
            alternatives,
        })
    }

    /// The template as written.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Number of ways the template can be read (2^optional groups, minus
    /// empty ones).
    pub fn alternative_count(&self) -> usize {
        self.alternatives.len()
    }

    /// Fields captured by every alternative.
    pub fn always_captured(&self) -> Vec<Field> {
        Field::ALL
            .into_iter()
            .filter(|f| {
                self.alternatives
                    .iter()
                    .all(|alt| alt.contains(&Seg::Cap(Some(*f))))
            })
            .collect()
    }

    /// Fields captured by at least one alternative.
    pub fn sometimes_captured(&self) -> Vec<Field> {
        Field::ALL
            .into_iter()
            .filter(|f| {
                self.alternatives
                    .iter()
                    .any(|alt| alt.contains(&Seg::Cap(Some(*f))))
            })
            .collect()
    }

    /// Matches alternative `index` against a file name stem.
    pub fn match_alternative(&self, index: usize, stem: &str) -> Option<Captures> {
        let alt = &self.alternatives[index];
        let hay: Vec<char> = stem.chars().collect();
        let mut pos = 0;
        let mut caps = Vec::new();
        for (i, seg) in alt.iter().enumerate() {
            match seg {
                Seg::Lit(lit) => pos = lit.match_at(&hay, pos)?,
                Seg::Cap(field) => {
                    let end = match alt.get(i + 1) {
                        Some(Seg::Lit(next)) => next.find_from(&hay, pos)?,
                        _ => hay.len(),
                    };
                    if let Some(f) = field {
                        let text: String = hay[pos..end].iter().collect();
                        caps.push((*f, text.trim().to_string()));
                    }
                    pos = end;
                }
            }
        }
        (pos == hay.len()).then_some(caps)
    }
}

/// Expands optional groups into flat sequences, "with the group" first.
fn expand(nodes: &[Node]) -> Vec<Vec<Node>> {
    let mut acc: Vec<Vec<Node>> = vec![Vec::new()];
    for node in nodes {
        match node {
            Node::Opt(inner) => {
                let options = expand(inner);
                let mut next = Vec::new();
                for prefix in &acc {
                    for opt in &options {
                        let mut v = prefix.clone();
                        v.extend(opt.iter().cloned());
                        next.push(v);
                    }
                    next.push(prefix.clone());
                }
                acc = next;
            }
            other => {
                for prefix in &mut acc {
                    prefix.push(other.clone());
                }
            }
        }
    }
    acc
}

/// Joins neighbouring text nodes into single literals.
fn merge(flat: Vec<Node>) -> Vec<Seg> {
    let mut segs = Vec::new();
    let mut text = String::new();
    for node in flat {
        match node {
            Node::Text(t) => text.push_str(&t),
            Node::Cap(f) => {
                if !text.is_empty() {
                    segs.push(Seg::Lit(Literal::new(&std::mem::take(&mut text))));
                }
                segs.push(Seg::Cap(f));
            }
            Node::Opt(_) => unreachable!("groups are expanded before merging"),
        }
    }
    if !text.is_empty() {
        segs.push(Seg::Lit(Literal::new(&text)));
    }
    segs
}

fn check_alternative(segs: &[Seg]) -> Result<(), String> {
    let mut seen = Vec::new();
    for pair in segs.windows(2) {
        if let [Seg::Cap(_), Seg::Cap(_)] = pair {
            return Err("two captures must be separated by some text, otherwise it is unclear where one ends".into());
        }
    }
    for seg in segs {
        if let Seg::Cap(Some(f)) = seg {
            if seen.contains(f) {
                return Err(format!("field `{}` is captured twice", f.name()));
            }
            seen.push(*f);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(src: &str) -> Template {
        Template::parse(src, 1, 7).unwrap()
    }

    fn first_match(tpl: &Template, stem: &str) -> Option<Captures> {
        (0..tpl.alternative_count()).find_map(|i| tpl.match_alternative(i, stem))
    }

    fn get(caps: &Captures, f: Field) -> &str {
        &caps.iter().find(|(g, _)| *g == f).unwrap().1
    }

    #[test]
    fn captures_split_on_first_occurrence_and_are_trimmed() {
        let tpl = t("{teacher} - {subject} - {class}");
        let caps = tpl
            .match_alternative(0, "  Ram  -  Maths - x -  8 ")
            .unwrap();
        assert_eq!(get(&caps, Field::Teacher), "Ram");
        assert_eq!(get(&caps, Field::Subject), "Maths");
        assert_eq!(get(&caps, Field::Class), "x -  8");
    }

    #[test]
    fn whitespace_in_literals_needs_at_least_one_space() {
        let tpl = t("{teacher} - {class}");
        assert!(tpl.match_alternative(0, "Ram-Prasad - 8").is_some());
        assert_eq!(
            get(
                &tpl.match_alternative(0, "Ram-Prasad - 8").unwrap(),
                Field::Teacher
            ),
            "Ram-Prasad"
        );
        assert!(tpl.match_alternative(0, "Ram-8").is_none());
    }

    #[test]
    fn letters_match_case_insensitively() {
        let tpl = t("Class {class} {subject}");
        let caps = tpl.match_alternative(0, "CLASS 8 Social Studies").unwrap();
        assert_eq!(get(&caps, Field::Class), "8");
        assert_eq!(get(&caps, Field::Subject), "Social Studies");
        assert!(tpl.match_alternative(0, "Grade 8 Maths").is_none());
    }

    #[test]
    fn literal_text_must_reach_the_end() {
        let tpl = t("{class}x");
        assert!(tpl.match_alternative(0, "8x").is_some());
        assert!(tpl.match_alternative(0, "8x9x").is_none());
        assert!(tpl.match_alternative(0, "8").is_none());
        let tpl = t("lesson");
        assert!(tpl.match_alternative(0, "Lesson").is_some());
        assert!(tpl.match_alternative(0, "Lessons").is_none());
    }

    #[test]
    fn discard_capture_and_empty_captures() {
        let tpl = t("{_} - {class}");
        let caps = tpl.match_alternative(0, "junk - 8").unwrap();
        assert_eq!(caps, vec![(Field::Class, "8".to_string())]);
        let tpl = t("{teacher}-{class}");
        let caps = tpl.match_alternative(0, "-8").unwrap();
        assert_eq!(get(&caps, Field::Teacher), "");
    }

    #[test]
    fn optional_groups_try_with_then_without() {
        let tpl = t("{class}[-{rest}]");
        assert_eq!(tpl.alternative_count(), 2);
        let with = tpl.match_alternative(0, "8-final-v2").unwrap();
        assert_eq!(get(&with, Field::Rest), "final-v2");
        assert!(tpl.match_alternative(0, "8").is_none());
        let without = tpl.match_alternative(1, "8").unwrap();
        assert_eq!(get(&without, Field::Class), "8");
        assert_eq!(first_match(&tpl, "8").unwrap().len(), 1);
    }

    #[test]
    fn nested_optional_groups_expand_in_order() {
        let tpl = t("{subject}[ {class}[ {rest}]]");
        assert_eq!(tpl.alternative_count(), 3);
        assert_eq!(tpl.always_captured(), vec![Field::Subject]);
        assert_eq!(
            tpl.sometimes_captured(),
            vec![Field::Class, Field::Subject, Field::Rest]
        );
    }

    #[test]
    fn escapes_produce_literal_braces_and_brackets() {
        let tpl = t("{{{class}}} {[}{subject}{]}");
        let caps = tpl.match_alternative(0, "{8} [Maths]").unwrap();
        assert_eq!(get(&caps, Field::Class), "8");
        assert_eq!(get(&caps, Field::Subject), "Maths");
        assert_eq!(tpl.source(), "{{{class}}} {[}{subject}{]}");
    }

    #[test]
    fn capture_names_may_have_spaces_inside_braces() {
        let tpl = t("{ class } - { subject }");
        assert!(tpl.match_alternative(0, "8 - Maths").is_some());
    }

    #[test]
    fn unicode_names_match() {
        let tpl = t("{teacher} - {subject}");
        let caps = tpl.match_alternative(0, "राम शर्मा - नेपाली").unwrap();
        assert_eq!(get(&caps, Field::Teacher), "राम शर्मा");
    }

    #[test]
    fn rejects_malformed_templates() {
        let cases = [
            ("{class", "never closed"),
            ("class}", "without a matching `{`"),
            ("{grade}", "unknown field `grade`"),
            ("[{class}", "never closed with `]`"),
            ("{class}]", "without a matching `[`"),
            ("{class}[]", "empty optional group"),
            ("", "template is empty"),
            ("{class}{subject}", "separated by some text"),
            ("{class} {class}", "captured twice"),
            ("[a][b][c][d][e][f][g]", "too many optional groups"),
        ];
        for (src, want) in cases {
            let e = Template::parse(src, 3, 7).unwrap_err();
            assert!(e.message.contains(want), "{src:?}: {}", e.message);
            assert_eq!(e.line, 3);
        }
    }

    #[test]
    fn error_columns_point_into_the_string() {
        let e = Template::parse("ab{nope}", 2, 7).unwrap_err();
        assert_eq!(e.column, 10);
    }

    #[test]
    fn literal_finds_whitespace_runs() {
        let lit = Literal::new(" - ");
        let hay: Vec<char> = "a  -  b".chars().collect();
        assert_eq!(lit.find_from(&hay, 0), Some(1));
        assert_eq!(lit.match_at(&hay, 1), Some(6));
        assert_eq!(lit.match_at(&hay, 0), None);
        let hay: Vec<char> = "a".chars().collect();
        assert_eq!(lit.match_at(&hay, 1), None);
    }
}
