//! Recursive-descent parser for pattern programs.
//!
//! ```text
//! program  := { statement NEWLINE }
//! statement:= "extensions" STRING { "," STRING }
//!           | "match" STRING
//!           | "let" FIELD "=" expr [ "when" expr ]
//!           | "warn" expr [ "when" expr ]
//!           | "reject" expr [ "when" expr ]
//! expr     := or
//! or       := and { "or" and }
//! and      := not { "and" not }
//! not      := "not" not | compare
//! compare  := sum [ ("==" | "!=" | "<" | "<=" | ">" | ">=" | "in") sum ]
//! sum      := product { ("+" | "-") product }
//! product  := unary { ("*" | "/" | "%") unary }
//! unary    := "-" unary | primary
//! primary  := INT | STRING | "true" | "false" | FIELD
//!           | FUNCTION "(" [ expr { "," expr } ] ")"
//!           | "(" expr ")" | "[" [ expr { "," expr } ] "]"
//! ```

use super::PatternError;
use super::ast::{Action, BinOp, Expr, Field, Part, Program, Rule, UnOp};
use super::builtins::Builtin;
use super::lexer::{Tok, Token};
use super::template::Template;

const KEYWORDS: [&str; 11] = [
    "extensions",
    "match",
    "let",
    "warn",
    "reject",
    "when",
    "and",
    "or",
    "not",
    "in",
    "true",
];

pub fn parse(tokens: Vec<Token>) -> Result<Program, PatternError> {
    let mut p = Parser { tokens, pos: 0 };
    let mut program = Program {
        extensions: Vec::new(),
        templates: Vec::new(),
        rules: Vec::new(),
    };
    let mut saw_extensions = false;
    loop {
        p.skip_newlines();
        let tok = p.peek().clone();
        let Tok::Ident(word) = &tok.tok else {
            if tok.tok == Tok::Eof {
                break;
            }
            return Err(
                p.error_here("expected a statement: extensions, match, let, warn or reject")
            );
        };
        p.advance();
        match word.as_str() {
            "extensions" => {
                if saw_extensions {
                    return Err(PatternError::new(
                        tok.line,
                        tok.col,
                        "`extensions` may only appear once",
                    ));
                }
                saw_extensions = true;
                loop {
                    let (s, line, col) = p.expect_string("a file extension like \"mp4\"")?;
                    let ext = s.trim().trim_start_matches('.').to_lowercase();
                    if ext.is_empty() || ext.contains(['/', '\\', '.', ' ']) {
                        return Err(PatternError::new(
                            line,
                            col,
                            format!("{s:?} is not a file extension; write it like \"mp4\""),
                        ));
                    }
                    program.extensions.push(ext);
                    if !p.eat(&Tok::Comma) {
                        break;
                    }
                }
            }
            "match" => {
                let (s, line, col) = p.expect_string("a template like \"{teacher} - {class}\"")?;
                program.templates.push(Template::parse(&s, line, col)?);
            }
            "let" => {
                let ftok = p.peek().clone();
                let field = match &ftok.tok {
                    Tok::Ident(name) => Field::from_name(name).ok_or_else(|| {
                        PatternError::new(
                            ftok.line,
                            ftok.col,
                            format!("`{name}` is not a field; let can set: {}", Field::list()),
                        )
                    })?,
                    _ => return Err(p.error_here("expected a field name after `let`")),
                };
                p.advance();
                p.expect(&Tok::Eq, "`=`")?;
                let expr = p.expr()?;
                let when = p.when()?;
                program.rules.push(Rule {
                    line: tok.line,
                    action: Action::Let(field, expr),
                    when,
                });
            }
            "warn" | "reject" => {
                let expr = p.expr()?;
                let when = p.when()?;
                let action = if word == "warn" {
                    Action::Warn(expr)
                } else {
                    Action::Reject(expr)
                };
                program.rules.push(Rule {
                    line: tok.line,
                    action,
                    when,
                });
            }
            other => {
                return Err(PatternError::new(
                    tok.line,
                    tok.col,
                    format!(
                        "unknown statement `{other}`; expected extensions, match, let, warn or reject"
                    ),
                ));
            }
        }
        if !matches!(p.peek().tok, Tok::Newline | Tok::Eof) {
            return Err(p.error_here("expected the end of the line"));
        }
    }
    Ok(program)
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    fn advance(&mut self) {
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
    }

    fn eat(&mut self, tok: &Tok) -> bool {
        if &self.peek().tok == tok {
            self.advance();
            true
        } else {
            false
        }
    }

    fn eat_word(&mut self, word: &str) -> bool {
        if matches!(&self.peek().tok, Tok::Ident(w) if w == word) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn skip_newlines(&mut self) {
        while self.eat(&Tok::Newline) {}
    }

    fn error_here(&self, msg: impl Into<String>) -> PatternError {
        let t = self.peek();
        let found = match &t.tok {
            Tok::Newline | Tok::Eof => "the end of the line".to_string(),
            Tok::Ident(w) => format!("`{w}`"),
            Tok::Str(s) => format!("{s:?}"),
            Tok::Int(n) => format!("`{n}`"),
            other => format!("`{}`", symbol(other)),
        };
        PatternError::new(t.line, t.col, format!("{}, found {found}", msg.into()))
    }

    fn expect(&mut self, tok: &Tok, what: &str) -> Result<(), PatternError> {
        if self.eat(tok) {
            Ok(())
        } else {
            Err(self.error_here(format!("expected {what}")))
        }
    }

    fn expect_string(&mut self, what: &str) -> Result<(String, usize, usize), PatternError> {
        let t = self.peek().clone();
        match t.tok {
            Tok::Str(s) => {
                self.advance();
                Ok((s, t.line, t.col))
            }
            _ => Err(self.error_here(format!("expected {what}"))),
        }
    }

    fn when(&mut self) -> Result<Option<Expr>, PatternError> {
        if self.eat_word("when") {
            Ok(Some(self.expr()?))
        } else {
            Ok(None)
        }
    }

    fn expr(&mut self) -> Result<Expr, PatternError> {
        self.or()
    }

    fn or(&mut self) -> Result<Expr, PatternError> {
        let mut lhs = self.and()?;
        while self.eat_word("or") {
            let rhs = self.and()?;
            lhs = Expr::Binary(BinOp::Or, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn and(&mut self) -> Result<Expr, PatternError> {
        let mut lhs = self.not()?;
        while self.eat_word("and") {
            let rhs = self.not()?;
            lhs = Expr::Binary(BinOp::And, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn not(&mut self) -> Result<Expr, PatternError> {
        if self.eat_word("not") {
            Ok(Expr::Unary(UnOp::Not, Box::new(self.not()?)))
        } else {
            self.compare()
        }
    }

    fn compare(&mut self) -> Result<Expr, PatternError> {
        let lhs = self.sum()?;
        let op = match &self.peek().tok {
            Tok::EqEq => BinOp::Eq,
            Tok::NotEq => BinOp::Ne,
            Tok::Lt => BinOp::Lt,
            Tok::Le => BinOp::Le,
            Tok::Gt => BinOp::Gt,
            Tok::Ge => BinOp::Ge,
            Tok::Ident(w) if w == "in" => BinOp::In,
            Tok::Eq => return Err(self.error_here("expected an expression (use `==` to compare)")),
            _ => return Ok(lhs),
        };
        self.advance();
        let rhs = self.sum()?;
        Ok(Expr::Binary(op, Box::new(lhs), Box::new(rhs)))
    }

    fn sum(&mut self) -> Result<Expr, PatternError> {
        let mut lhs = self.product()?;
        loop {
            let op = match self.peek().tok {
                Tok::Plus => BinOp::Add,
                Tok::Minus => BinOp::Sub,
                _ => return Ok(lhs),
            };
            self.advance();
            let rhs = self.product()?;
            lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
    }

    fn product(&mut self) -> Result<Expr, PatternError> {
        let mut lhs = self.unary()?;
        loop {
            let op = match self.peek().tok {
                Tok::Star => BinOp::Mul,
                Tok::Slash => BinOp::Div,
                Tok::Percent => BinOp::Rem,
                _ => return Ok(lhs),
            };
            self.advance();
            let rhs = self.unary()?;
            lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
    }

    fn unary(&mut self) -> Result<Expr, PatternError> {
        if self.eat(&Tok::Minus) {
            Ok(Expr::Unary(UnOp::Neg, Box::new(self.unary()?)))
        } else {
            self.primary()
        }
    }

    fn list(&mut self, close: &Tok) -> Result<Vec<Expr>, PatternError> {
        let mut items = Vec::new();
        if self.eat(close) {
            return Ok(items);
        }
        loop {
            items.push(self.expr()?);
            if self.eat(close) {
                return Ok(items);
            }
            self.expect(&Tok::Comma, &format!("`,` or `{}`", symbol(close)))?;
        }
    }

    fn primary(&mut self) -> Result<Expr, PatternError> {
        let t = self.peek().clone();
        match t.tok {
            Tok::Int(n) => {
                self.advance();
                Ok(Expr::Int(n))
            }
            Tok::Str(s) => {
                self.advance();
                Ok(Expr::Str(interpolate(&s, t.line, t.col)?))
            }
            Tok::LParen => {
                self.advance();
                let e = self.expr()?;
                self.expect(&Tok::RParen, "`)`")?;
                Ok(e)
            }
            Tok::LBracket => {
                self.advance();
                Ok(Expr::List(self.list(&Tok::RBracket)?))
            }
            Tok::Ident(name) => {
                self.advance();
                match name.as_str() {
                    "true" => return Ok(Expr::Bool(true)),
                    "false" => return Ok(Expr::Bool(false)),
                    _ => {}
                }
                if self.eat(&Tok::LParen) {
                    let b = Builtin::from_name(&name).ok_or_else(|| {
                        PatternError::new(
                            t.line,
                            t.col,
                            format!("unknown function `{name}`; available: {}", Builtin::list()),
                        )
                    })?;
                    let args = self.list(&Tok::RParen)?;
                    if args.len() != b.arity() {
                        return Err(PatternError::new(
                            t.line,
                            t.col,
                            format!(
                                "{name}() takes {} argument{}, got {}",
                                b.arity(),
                                if b.arity() == 1 { "" } else { "s" },
                                args.len()
                            ),
                        ));
                    }
                    return Ok(Expr::Call(b, args));
                }
                if let Some(f) = Field::from_name(&name) {
                    return Ok(Expr::Field(f));
                }
                let msg = if KEYWORDS.contains(&name.as_str()) {
                    format!("`{name}` cannot be used here")
                } else {
                    format!("unknown name `{name}`; fields are: {}", Field::list())
                };
                Err(PatternError::new(t.line, t.col, msg))
            }
            _ => Err(self.error_here("expected an expression")),
        }
    }
}

fn symbol(tok: &Tok) -> &'static str {
    match tok {
        Tok::Eq => "=",
        Tok::EqEq => "==",
        Tok::NotEq => "!=",
        Tok::Lt => "<",
        Tok::Le => "<=",
        Tok::Gt => ">",
        Tok::Ge => ">=",
        Tok::Plus => "+",
        Tok::Minus => "-",
        Tok::Star => "*",
        Tok::Slash => "/",
        Tok::Percent => "%",
        Tok::LParen => "(",
        Tok::RParen => ")",
        Tok::LBracket => "[",
        Tok::RBracket => "]",
        Tok::Comma => ",",
        _ => "?",
    }
}

/// Splits `"Class {class}"` into text and field parts. `{{`/`}}` are literal
/// braces.
fn interpolate(s: &str, line: usize, col: usize) -> Result<Vec<Part>, PatternError> {
    let chars: Vec<char> = s.chars().collect();
    let mut parts = Vec::new();
    let mut text = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            '{' | '}' if chars.get(i + 1) == Some(&c) => {
                text.push(c);
                i += 2;
                continue;
            }
            '{' => {
                let close = chars[i..].iter().position(|&c| c == '}').ok_or_else(|| {
                    PatternError::new(line, col + 1 + i, "`{` is never closed with `}`")
                })?;
                let name: String = chars[i + 1..i + close].iter().collect();
                let field = Field::from_name(name.trim()).ok_or_else(|| {
                    PatternError::new(
                        line,
                        col + 1 + i,
                        format!(
                            "unknown field `{}` in string; fields are: {} (write {{{{ for a literal brace)",
                            name.trim(),
                            Field::list()
                        ),
                    )
                })?;
                if !text.is_empty() {
                    parts.push(Part::Text(std::mem::take(&mut text)));
                }
                parts.push(Part::Field(field));
                i += close + 1;
                continue;
            }
            '}' => {
                return Err(PatternError::new(
                    line,
                    col + 1 + i,
                    "`}` without a matching `{`; write `}}` for a literal brace",
                ));
            }
            c => text.push(c),
        }
        i += 1;
    }
    if !text.is_empty() || parts.is_empty() {
        parts.push(Part::Text(text));
    }
    Ok(parts)
}

#[cfg(test)]
mod tests {
    use super::super::lexer::lex;
    use super::*;

    fn program(src: &str) -> Program {
        parse(lex(src).unwrap()).unwrap()
    }

    fn err(src: &str) -> PatternError {
        parse(lex(src).unwrap()).unwrap_err()
    }

    fn expr(src: &str) -> Expr {
        let p = program(&format!("warn {src}"));
        match &p.rules[0].action {
            Action::Warn(e) => e.clone(),
            _ => unreachable!(),
        }
    }

    #[test]
    fn parses_statements() {
        let p = program(
            "# comment\n\nextensions \"MP4\", \".m4v\"\nmatch \"{class}\"\nlet subject = \"x\" when class == 1\nwarn \"w\"\nreject \"r\" when true\n",
        );
        assert_eq!(p.extensions, vec!["mp4", "m4v"]);
        assert_eq!(p.templates.len(), 1);
        assert_eq!(p.rules.len(), 3);
        assert_eq!(p.rules[0].line, 5);
        assert!(matches!(p.rules[0].action, Action::Let(Field::Subject, _)));
        assert!(p.rules[0].when.is_some());
        assert!(matches!(p.rules[1].action, Action::Warn(_)));
        assert!(p.rules[1].when.is_none());
        assert!(matches!(p.rules[2].action, Action::Reject(_)));
    }

    #[test]
    fn precedence_and_associativity() {
        use BinOp::*;
        let b = |op, l, r| Expr::Binary(op, Box::new(l), Box::new(r));
        assert_eq!(
            expr("1 + 2 * 3"),
            b(Add, Expr::Int(1), b(Mul, Expr::Int(2), Expr::Int(3)))
        );
        assert_eq!(
            expr("1 - 2 - 3"),
            b(Sub, b(Sub, Expr::Int(1), Expr::Int(2)), Expr::Int(3))
        );
        assert_eq!(
            expr("true or false and not true"),
            b(
                Or,
                Expr::Bool(true),
                b(
                    And,
                    Expr::Bool(false),
                    Expr::Unary(UnOp::Not, Box::new(Expr::Bool(true)))
                )
            )
        );
        assert_eq!(
            expr("(1 + 2) % 4 / 1"),
            b(
                Div,
                b(Rem, b(Add, Expr::Int(1), Expr::Int(2)), Expr::Int(4)),
                Expr::Int(1)
            )
        );
        assert_eq!(
            expr("-class"),
            Expr::Unary(UnOp::Neg, Box::new(Expr::Field(Field::Class)))
        );
    }

    #[test]
    fn comparisons_lists_and_calls() {
        for (src, op) in [
            ("1 == 1", BinOp::Eq),
            ("1 != 1", BinOp::Ne),
            ("1 < 1", BinOp::Lt),
            ("1 <= 1", BinOp::Le),
            ("1 > 1", BinOp::Gt),
            ("1 >= 1", BinOp::Ge),
            ("1 in [1]", BinOp::In),
        ] {
            assert!(
                matches!(expr(src), Expr::Binary(o, _, _) if o == op),
                "{src}"
            );
        }
        assert_eq!(expr("[]"), Expr::List(vec![]));
        assert_eq!(
            expr("[1,\n 2]"),
            Expr::List(vec![Expr::Int(1), Expr::Int(2)])
        );
        assert_eq!(
            expr("upper(syllabus)"),
            Expr::Call(Builtin::Upper, vec![Expr::Field(Field::Syllabus)])
        );
        assert_eq!(expr("false"), Expr::Bool(false));
    }

    #[test]
    fn string_interpolation() {
        assert_eq!(
            expr("\"Class {class}: {{x}}\""),
            Expr::Str(vec![
                Part::Text("Class ".into()),
                Part::Field(Field::Class),
                Part::Text(": {x}".into()),
            ])
        );
        assert_eq!(expr("\"\""), Expr::Str(vec![Part::Text(String::new())]));
        assert_eq!(
            expr("\"{ subject }\""),
            Expr::Str(vec![Part::Field(Field::Subject)])
        );
    }

    #[test]
    fn reports_helpful_errors() {
        let cases = [
            ("42", "expected a statement"),
            ("extensions \"mp4\"\nextensions \"m4v\"", "only appear once"),
            ("extensions \"a.b\"", "not a file extension"),
            ("extensions \"\"", "not a file extension"),
            ("extensions mp4", "expected a file extension"),
            ("match class", "expected a template"),
            ("match \"{grade}\"", "unknown field `grade`"),
            ("let grade = 1", "`grade` is not a field"),
            ("let 1 = 1", "expected a field name"),
            ("let class 1", "expected `=`"),
            ("lett class = 1", "unknown statement `lett`"),
            ("warn \"x\" \"y\"", "expected the end of the line"),
            ("warn shout(1)", "unknown function `shout`"),
            ("warn upper(1, 2)", "upper() takes 1 argument, got 2"),
            ("warn replace(1)", "replace() takes 3 arguments, got 1"),
            ("warn grade", "unknown name `grade`"),
            ("warn when", "`when` cannot be used here"),
            ("warn (1", "expected `)`"),
            ("warn [1 2]", "expected `,` or `]`"),
            ("warn class = 1", "use `==` to compare"),
            ("warn", "expected an expression, found the end of the line"),
            ("warn \"{grade}\"", "unknown field `grade` in string"),
            ("warn \"{class\"", "never closed"),
            ("warn \"a}\"", "without a matching `{`"),
            ("warn +", "found `+`"),
            ("warn 1 +", "expected an expression"),
            ("let class = 1 when", "expected an expression"),
        ];
        for (src, want) in cases {
            let e = err(src);
            assert!(e.message.contains(want), "{src:?}: {}", e.message);
        }
    }

    #[test]
    fn error_positions_point_at_the_problem() {
        let e = err("match \"{class}\"\nlet grade = 1");
        assert_eq!((e.line, e.column), (2, 5));
        let e = err("warn \"ab{nope}\"");
        assert_eq!((e.line, e.column), (1, 9));
    }

    #[test]
    fn found_descriptions_cover_token_kinds() {
        assert!(err("warn 1 2").message.contains("found `2`"));
        assert!(err("warn 1 \"s\"").message.contains("found \"s\""));
        assert!(err("warn 1 x").message.contains("found `x`"));
        assert!(err("warn (1").message.contains("found the end of the line"));
        for sym in [
            "=", "==", "!=", "<", "<=", ">", ">=", "*", "/", "%", ")", "]", ",",
        ] {
            let e = err(&format!("let {sym}"));
            assert!(
                e.message.contains(&format!("found `{sym}`")),
                "{sym}: {}",
                e.message
            );
        }
        assert_eq!(symbol(&Tok::Newline), "?");
    }
}
