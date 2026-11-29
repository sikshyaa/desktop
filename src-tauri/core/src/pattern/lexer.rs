//! Turns pattern source text into tokens.
//!
//! The language is line based: a newline ends a statement, except inside
//! `(...)` or `[...]`, where newlines are ignored so long expressions can be
//! wrapped. `#` starts a comment that runs to the end of the line.

use super::PatternError;

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Ident(String),
    Str(String),
    Int(i64),
    Newline,
    Eq,
    EqEq,
    NotEq,
    Lt,
    Le,
    Gt,
    Ge,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    LParen,
    RParen,
    LBracket,
    RBracket,
    Comma,
    Eof,
}

/// A token with the position (1-based line and column) where it starts.
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub tok: Tok,
    pub line: usize,
    pub col: usize,
}

pub fn lex(src: &str) -> Result<Vec<Token>, PatternError> {
    let chars: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    let mut line = 1;
    let mut col = 1;
    let mut depth = 0usize;

    macro_rules! push {
        ($tok:expr, $l:expr, $c:expr) => {
            out.push(Token {
                tok: $tok,
                line: $l,
                col: $c,
            })
        };
    }

    while i < chars.len() {
        let c = chars[i];
        let (tl, tc) = (line, col);
        match c {
            '\n' => {
                if depth == 0 {
                    push!(Tok::Newline, tl, tc);
                }
                i += 1;
                line += 1;
                col = 1;
                continue;
            }
            c if c.is_whitespace() => {}
            '#' => {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                    col += 1;
                }
                continue;
            }
            '"' => {
                i += 1;
                col += 1;
                let mut s = String::new();
                loop {
                    let Some(&c) = chars.get(i) else {
                        return Err(PatternError::new(tl, tc, "unterminated string"));
                    };
                    match c {
                        '"' => break,
                        '\n' => return Err(PatternError::new(tl, tc, "unterminated string")),
                        '\\' => {
                            let esc = chars.get(i + 1).copied();
                            let real = match esc {
                                Some('"') => '"',
                                Some('\\') => '\\',
                                Some('n') => '\n',
                                Some('t') => '\t',
                                _ => {
                                    return Err(PatternError::new(
                                        line,
                                        col,
                                        "unknown escape; use \\\", \\\\, \\n or \\t",
                                    ));
                                }
                            };
                            s.push(real);
                            i += 2;
                            col += 2;
                        }
                        c => {
                            s.push(c);
                            i += 1;
                            col += 1;
                        }
                    }
                }
                push!(Tok::Str(s), tl, tc);
                i += 1;
                col += 1;
                continue;
            }
            c if c.is_ascii_digit() => {
                let start = i;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }
                let text: String = chars[start..i].iter().collect();
                let n = text
                    .parse::<i64>()
                    .map_err(|_| PatternError::new(tl, tc, "number is too large"))?;
                col += i - start;
                push!(Tok::Int(n), tl, tc);
                continue;
            }
            c if c.is_alphabetic() || c == '_' => {
                let start = i;
                while i < chars.len()
                    && (chars[i].is_alphanumeric()
                        || chars[i] == '_'
                        || crate::library::is_mark(chars[i]))
                {
                    i += 1;
                }
                col += i - start;
                push!(Tok::Ident(chars[start..i].iter().collect()), tl, tc);
                continue;
            }
            _ => {
                let next = chars.get(i + 1).copied();
                let (tok, len) = match (c, next) {
                    ('=', Some('=')) => (Tok::EqEq, 2),
                    ('!', Some('=')) => (Tok::NotEq, 2),
                    ('<', Some('=')) => (Tok::Le, 2),
                    ('>', Some('=')) => (Tok::Ge, 2),
                    ('=', _) => (Tok::Eq, 1),
                    ('<', _) => (Tok::Lt, 1),
                    ('>', _) => (Tok::Gt, 1),
                    ('+', _) => (Tok::Plus, 1),
                    ('-', _) => (Tok::Minus, 1),
                    ('*', _) => (Tok::Star, 1),
                    ('/', _) => (Tok::Slash, 1),
                    ('%', _) => (Tok::Percent, 1),
                    ('(', _) => (Tok::LParen, 1),
                    (')', _) => (Tok::RParen, 1),
                    ('[', _) => (Tok::LBracket, 1),
                    (']', _) => (Tok::RBracket, 1),
                    (',', _) => (Tok::Comma, 1),
                    _ => {
                        return Err(PatternError::new(
                            tl,
                            tc,
                            format!("unexpected character `{c}`"),
                        ));
                    }
                };
                match tok {
                    Tok::LParen | Tok::LBracket => depth += 1,
                    Tok::RParen | Tok::RBracket => depth = depth.saturating_sub(1),
                    _ => {}
                }
                push!(tok, tl, tc);
                i += len;
                col += len;
                continue;
            }
        }
        i += 1;
        col += 1;
    }
    out.push(Token {
        tok: Tok::Newline,
        line,
        col,
    });
    out.push(Token {
        tok: Tok::Eof,
        line,
        col,
    });
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toks(src: &str) -> Vec<Tok> {
        lex(src).unwrap().into_iter().map(|t| t.tok).collect()
    }

    #[test]
    fn lexes_every_operator() {
        assert_eq!(
            toks("= == != < <= > >= + - * / % ( ) [ ] ,"),
            vec![
                Tok::Eq,
                Tok::EqEq,
                Tok::NotEq,
                Tok::Lt,
                Tok::Le,
                Tok::Gt,
                Tok::Ge,
                Tok::Plus,
                Tok::Minus,
                Tok::Star,
                Tok::Slash,
                Tok::Percent,
                Tok::LParen,
                Tok::RParen,
                Tok::LBracket,
                Tok::RBracket,
                Tok::Comma,
                Tok::Newline,
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn lexes_identifiers_numbers_strings_and_comments() {
        assert_eq!(
            toks("let x_1 = 42 # comment\n\"a\\\"b\\\\c\\n\\t\""),
            vec![
                Tok::Ident("let".into()),
                Tok::Ident("x_1".into()),
                Tok::Eq,
                Tok::Int(42),
                Tok::Newline,
                Tok::Str("a\"b\\c\n\t".into()),
                Tok::Newline,
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn unicode_identifiers_and_strings() {
        assert_eq!(
            toks("\"नेपाली\" कक्षा"),
            vec![
                Tok::Str("नेपाली".into()),
                Tok::Ident("कक्षा".into()),
                Tok::Newline,
                Tok::Eof
            ]
        );
    }

    #[test]
    fn newlines_inside_brackets_are_ignored() {
        assert_eq!(
            toks("f(\n1,\n[2\n])\n"),
            vec![
                Tok::Ident("f".into()),
                Tok::LParen,
                Tok::Int(1),
                Tok::Comma,
                Tok::LBracket,
                Tok::Int(2),
                Tok::RBracket,
                Tok::RParen,
                Tok::Newline,
                Tok::Newline,
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn records_positions() {
        let t = lex("a\n  bb").unwrap();
        assert_eq!((t[0].line, t[0].col), (1, 1));
        assert_eq!((t[2].line, t[2].col), (2, 3));
    }

    #[test]
    fn reports_errors_with_positions() {
        let e = lex("let x = \"abc").unwrap_err();
        assert_eq!((e.line, e.column), (1, 9));
        assert!(e.message.contains("unterminated"));

        let e = lex("\"abc\ndef\"").unwrap_err();
        assert!(e.message.contains("unterminated"));

        let e = lex("\"a\\qb\"").unwrap_err();
        assert!(e.message.contains("unknown escape"));

        let e = lex("x = 99999999999999999999").unwrap_err();
        assert!(e.message.contains("too large"));

        let e = lex("a & b").unwrap_err();
        assert_eq!(e.message, "unexpected character `&`");
        assert_eq!(e.column, 3);
    }
}
