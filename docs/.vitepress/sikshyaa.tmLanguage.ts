// TextMate grammar for the Sikshyaa pattern language, so ```sikshyaa code
// blocks are highlighted in the docs. Keep the word lists in sync with
// src-tauri/core/src/pattern and src/lib/pattern-lang/language.ts.

const FIELDS =
  "teacher|class|subject|syllabus|chapter|chapter_title|lesson|lesson_title|rest";
const FUNCTIONS =
  "upper|lower|trim|title|len|int|text|major|minor|is_number|is_int|replace|contains|starts_with|ends_with|default";

export const sikshyaaGrammar = {
  name: "sikshyaa",
  scopeName: "source.sikshyaa",
  aliases: ["pattern"],
  patterns: [
    { include: "#comment" },
    {
      // `match "template"`: the string is a template.
      begin: '^\\s*(match)\\s*(")',
      beginCaptures: {
        1: { name: "keyword.control.sikshyaa" },
        2: { name: "string.quoted.double.sikshyaa" },
      },
      end: '(")|$',
      endCaptures: { 1: { name: "string.quoted.double.sikshyaa" } },
      contentName: "string.quoted.double.sikshyaa",
      patterns: [
        { include: "#escape" },
        {
          match: "\\{(\\[|\\])\\}",
          name: "constant.character.escape.sikshyaa",
        },
        {
          match: `\\{\\s*(?:${FIELDS}|_)\\s*\\}`,
          name: "variable.parameter.capture.sikshyaa",
        },
        { match: '\\{[^}"]*\\}?', name: "invalid.illegal.sikshyaa" },
        { match: "[\\[\\]]", name: "keyword.operator.optional.sikshyaa" },
      ],
    },
    {
      match: "^\\s*(extensions|match|let|warn|reject)\\b",
      name: "keyword.control.sikshyaa",
    },
    { include: "#expression" },
  ],
  repository: {
    comment: { match: "#.*$", name: "comment.line.number-sign.sikshyaa" },
    escape: {
      patterns: [
        { match: '\\\\["\\\\nt]', name: "constant.character.escape.sikshyaa" },
        { match: "\\{\\{|\\}\\}", name: "constant.character.escape.sikshyaa" },
      ],
    },
    expression: {
      patterns: [
        { include: "#comment" },
        {
          begin: '"',
          end: '"|$',
          name: "string.quoted.double.sikshyaa",
          patterns: [
            { include: "#escape" },
            {
              match: `\\{\\s*(?:${FIELDS})\\s*\\}`,
              name: "variable.other.interpolation.sikshyaa",
            },
            { match: '\\{[^}"]*\\}?', name: "invalid.illegal.sikshyaa" },
          ],
        },
        {
          match: "\\b(when|and|or|not|in)\\b",
          name: "keyword.operator.word.sikshyaa",
        },
        { match: "\\b(true|false)\\b", name: "constant.language.sikshyaa" },
        { match: "\\b\\d+\\b", name: "constant.numeric.sikshyaa" },
        {
          match: `\\b(${FUNCTIONS})(?=\\s*\\()`,
          name: "entity.name.function.sikshyaa",
        },
        { match: `\\b(${FIELDS})\\b`, name: "variable.other.field.sikshyaa" },
        {
          match: "==|!=|<=|>=|[=<>+\\-*/%]",
          name: "keyword.operator.sikshyaa",
        },
      ],
    },
  },
};
