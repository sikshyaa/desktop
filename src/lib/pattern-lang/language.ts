// CodeMirror support for the Sikshyaa pattern language.
//
// Highlighting runs here in TypeScript so it is instant while typing; the Rust
// compiler (via `check_pattern`) stays the authority on whether a pattern is
// valid and supplies the diagnostics. Keep the word lists in sync with
// core/src/pattern/{ast,builtins,parser}.rs.

import {
  HighlightStyle,
  StreamLanguage,
  syntaxHighlighting,
  type StreamParser,
  type StringStream,
} from "@codemirror/language";
import { tags as t } from "@lezer/highlight";

export const STATEMENTS = ["extensions", "match", "let", "warn", "reject"];
export const WORD_OPERATORS = ["when", "and", "or", "not", "in"];
export const FIELDS = [
  "teacher",
  "class",
  "subject",
  "syllabus",
  "chapter",
  "chapter_title",
  "lesson",
  "lesson_title",
  "rest",
];
export const FUNCTIONS: Record<string, string> = {
  upper: "upper(text)",
  lower: "lower(text)",
  trim: "trim(text)",
  title: "title(text)",
  len: "len(text or list)",
  int: "int(text)",
  text: "text(value)",
  major: "major(lesson)",
  minor: "minor(lesson)",
  is_number: "is_number(text)",
  is_int: "is_int(text)",
  replace: "replace(text, from, to)",
  contains: "contains(text, part)",
  starts_with: "starts_with(text, start)",
  ends_with: "ends_with(text, end)",
  default: "default(value, fallback)",
};

interface State {
  /** Inside a string literal. */
  inString: boolean;
  /** The string belongs to a `match` statement, so it is a template. */
  template: boolean;
  /** The first word of the current statement. */
  statement: string | null;
}

/** Reads `{...}` (the opening brace already peeked) and classifies it. */
function brace(stream: StringStream, template: boolean): string {
  stream.next(); // {
  let name = "";
  while (!stream.eol()) {
    const ch = stream.next()!;
    if (ch === "}") {
      const n = name.trim();
      if (template && (n === "[" || n === "]")) return "escape";
      if (template && n === "_") return "labelName";
      if (FIELDS.includes(n))
        return template ? "labelName" : "variableName.special";
      return "invalid";
    }
    if (ch === '"') {
      stream.backUp(1);
      return "invalid"; // unclosed brace
    }
    name += ch;
  }
  return "invalid";
}

function stringToken(stream: StringStream, state: State): string {
  const ch = stream.peek()!;
  if (ch === '"') {
    stream.next();
    state.inString = false;
    return "string";
  }
  if (ch === "\\") {
    stream.next();
    stream.next();
    return "escape";
  }
  if ((ch === "{" || ch === "}") && stream.match(ch + ch)) return "escape";
  if (ch === "{") return brace(stream, state.template);
  if (ch === "}") {
    stream.next();
    return "invalid";
  }
  if (state.template && (ch === "[" || ch === "]")) {
    stream.next();
    return "meta";
  }
  // Plain text up to the next special character.
  while (!stream.eol()) {
    const c = stream.peek()!;
    if (c === '"' || c === "\\" || c === "{" || c === "}") break;
    if (state.template && (c === "[" || c === "]")) break;
    stream.next();
  }
  return "string";
}

const parser: StreamParser<State> = {
  name: "sikshyaa-pattern",
  startState: () => ({ inString: false, template: false, statement: null }),
  copyState: (s) => ({ ...s }),
  token(stream, state) {
    if (stream.sol()) {
      // Strings never span lines; a new line starts a new statement unless
      // it continues a bracketed expression (rare; treated the same).
      state.inString = false;
      if (!stream.string.trim().startsWith("#")) state.statement = null;
    }
    if (state.inString) return stringToken(stream, state);
    if (stream.eatSpace()) return null;

    const ch = stream.peek()!;
    if (ch === "#") {
      stream.skipToEnd();
      return "comment";
    }
    if (ch === '"') {
      stream.next();
      state.inString = true;
      state.template = state.statement === "match";
      return "string";
    }
    if (stream.match(/^\d+/)) return "number";
    if (stream.match(/^[\p{L}_][\p{L}\p{M}\p{N}_]*/u)) {
      const word = stream.current();
      if (state.statement === null) {
        state.statement = word;
        return STATEMENTS.includes(word) ? "keyword" : "invalid";
      }
      if (WORD_OPERATORS.includes(word)) return "operatorKeyword";
      if (word === "true" || word === "false") return "bool";
      if (FIELDS.includes(word)) return "propertyName";
      if (stream.match(/^\s*\(/, false))
        return word in FUNCTIONS ? "variableName.function" : "invalid";
      return "invalid";
    }
    if (stream.match(/^(==|!=|<=|>=|[=<>+\-*/%])/)) return "operator";
    if (stream.match(/^[()[\],]/)) return "punctuation";
    stream.next();
    return "invalid";
  },
  languageData: { commentTokens: { line: "#" } },
};

export const patternLanguage = StreamLanguage.define(parser);

/** Colours come from CSS variables so they follow the light/dark theme. */
export const patternHighlight = syntaxHighlighting(
  HighlightStyle.define([
    { tag: t.comment, color: "var(--ink-soft)", fontStyle: "italic" },
    { tag: t.keyword, color: "var(--accent)", fontWeight: "700" },
    { tag: t.operatorKeyword, color: "var(--accent)" },
    { tag: t.bool, color: "var(--hl-number)" },
    { tag: t.number, color: "var(--hl-number)" },
    { tag: t.string, color: "var(--hl-string)" },
    { tag: t.escape, color: "var(--hl-number)" },
    { tag: t.propertyName, color: "var(--hl-field)", fontWeight: "600" },
    {
      tag: t.labelName,
      color: "var(--hl-field)",
      fontWeight: "700",
      backgroundColor: "var(--hl-capture-bg)",
      borderRadius: "3px",
    },
    {
      tag: t.special(t.variableName),
      color: "var(--hl-field)",
      fontWeight: "700",
    },
    { tag: t.function(t.variableName), color: "var(--hl-func)" },
    { tag: t.meta, color: "var(--accent)", fontWeight: "700" },
    { tag: t.operator, color: "var(--ink-soft)" },
    { tag: t.punctuation, color: "var(--ink-soft)" },
    {
      tag: t.invalid,
      color: "var(--accent)",
      textDecoration: "underline wavy",
    },
  ]),
);
