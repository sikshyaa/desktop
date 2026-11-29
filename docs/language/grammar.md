# Grammar

The formal definition of the pattern language, for implementers and the
curious. The implementation lives in `src-tauri/core/src/pattern/`.

## Lexical structure

- Source is UTF-8 text. A **newline** ends a statement, except inside
  `( … )` or `[ … ]`, where newlines are ignored so long expressions can wrap.
- `#` starts a comment that runs to the end of the line.
- **Identifiers**: a letter or `_`, then letters, digits, `_` or combining
  marks (any script).
- **Integers**: ASCII digits, fitting a signed 64-bit integer. There are no
  negative literals; `-5` is unary minus applied to `5`.
- **Strings**: `"` … `"` on one line, with escapes `\"`, `\\`, `\n`, `\t`.
  Any other `\x` is an error.
- **Symbols**: `= == != < <= > >= + - * / % ( ) [ ] ,`

Keywords (not usable as names): `extensions match let warn reject when and
or not in true false`.

## Statements

```text
program    = { [ statement ] NEWLINE } ;
statement  = "extensions" STRING { "," STRING }
           | "match" STRING                        (* parsed as a template *)
           | "let" FIELD "=" expr [ "when" expr ]
           | "warn" expr [ "when" expr ]
           | "reject" expr [ "when" expr ] ;
```

Static rules, checked when the pattern is compiled:

- at least one `match`;
- `extensions` at most once; each extension non-empty, without `/ \ .` or
  spaces after removing one leading dot; stored lower-case;
- `class` and `subject` are each either captured by every alternative of every
  template, or assigned by a `let` without `when`;
- function names exist and have the right number of arguments; names are
  fields; `let` targets are fields.

## Expressions

```text
expr     = or ;
or       = and { "or" and } ;
and      = not { "and" not } ;
not      = "not" not | compare ;
compare  = sum [ ( "==" | "!=" | "<" | "<=" | ">" | ">=" | "in" ) sum ] ;
sum      = product { ( "+" | "-" ) product } ;
product  = unary { ( "*" | "/" | "%" ) unary } ;
unary    = "-" unary | primary ;
primary  = INTEGER | STRING | "true" | "false" | FIELD
         | FUNCTION "(" [ expr { "," expr } ] ")"
         | "(" expr ")"
         | "[" [ expr { "," expr } ] "]" ;
```

Comparisons are non-associative (at most one per `compare`). Binary operators
of equal precedence associate to the left.

**String interpolation.** Inside an expression string, `{name}` (spaces
allowed around the name) is replaced by the text of field `name`;
<code v-pre>{{</code> and <code v-pre>}}</code> are literal braces. Any other `{…}` is a compile error.

## Templates

```text
template = { item } ;                       (* non-empty *)
item     = text | capture | "[" template "]" ;
capture  = "{" ws ( FIELD | "_" ) ws "}" ;
text     = literal characters | "{{" | "}}" | "{[}" | "{]}" ;
```

**Expansion.** Each optional group doubles the alternatives; for a group the
"present" alternative precedes the "absent" one, and alternatives are ordered
left-to-right by group. Alternatives that would be empty are dropped. At most
6 groups per template. Within an alternative, adjacent text items are merged;
two captures may not be adjacent, and a field may be captured at most once.

**Literals.** A run of whitespace in template text matches one or more
whitespace characters (greedy). Other characters match case-insensitively
(Unicode lower-case comparison).

**Matching an alternative** against the stem `s` (file name without the
last `.extension`), position `p = 0`:

- text: must match at `p`; `p` moves past it;
- capture followed by text `T`: captures `s[p .. q)` where `q` is the
  **smallest** position ≥ `p` at which `T` matches; `p = q`;
- capture at the end: captures `s[p ..]`;
- succeed iff `p` is at the end of `s`. Captured text is trimmed.

**Typing.** Captured `class` / `chapter` must parse as an integer in
`0 ..= 4294967295` (optional sign, leading zeros allowed) and become numbers;
captured `lesson` must parse as a finite decimal ≥ 0 and < 2³¹−1 and stays
text; other captures are text. A typing failure makes the alternative fail.

**Selection.** Templates are tried in source order and, within one, its
alternatives in order. The first alternative that matches and types
successfully is used. If none does, the file is skipped with the last typing
error seen, or a "does not match" message.

## Evaluation

1. If `chapter` was not captured and `lesson` was, `chapter` is set to
   `floor(lesson)`.
2. Rules run in source order. A `when` must evaluate to a boolean. `let`
   stores a value; `warn` appends `text(value)`; `reject` stops with
   `text(value)`.
3. Unset fields read as `""`.
4. Any runtime error skips the file with `pattern line N: <message>`.

Value semantics: `==`/`!=` compare structurally (different kinds are never
equal); ordering needs two integers or two strings (strings by code point);
`in` tests list membership or substring; `+` adds integers or, if either side
is a string, concatenates text forms; `- * / %` are checked 64-bit integer
operations (division truncates, by zero is an error); `and`/`or` short-circuit
and need booleans.

## Finalisation

- `class`: required; integer or text holding an integer, in `0 ..= 4294967295`.
- `subject`: required (must have been captured or assigned).
- `lesson`: empty, or a valid lesson number.
- `chapter`: if unset or empty, `floor(lesson)` or `0`; otherwise a
  non-negative integer.
- `syllabus`: case-insensitive `old` → old; `new` or empty → new; else error.
- Text fields accept strings or integers; booleans and lists are errors.
