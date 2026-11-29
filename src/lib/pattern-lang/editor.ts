// Editor extensions for the pattern language: autocomplete, compiler
// diagnostics, and a notebook-styled theme.

import {
  autocompletion,
  closeBrackets,
  closeBracketsKeymap,
  completionKeymap,
  type Completion,
  type CompletionContext,
  type CompletionResult,
} from "@codemirror/autocomplete";
import { defaultKeymap, history, historyKeymap } from "@codemirror/commands";
import { bracketMatching } from "@codemirror/language";
import { linter, lintGutter, type Diagnostic } from "@codemirror/lint";
import type { Extension, Text } from "@codemirror/state";
import {
  EditorView,
  highlightActiveLine,
  highlightActiveLineGutter,
  keymap,
  lineNumbers,
} from "@codemirror/view";
import type { CommandError } from "$lib/api";
import {
  FIELDS,
  FUNCTIONS,
  patternHighlight,
  patternLanguage,
  STATEMENTS,
  WORD_OPERATORS,
} from "./language";

const FIELD_INFO: Record<string, string> = {
  teacher: "teacher's name",
  class: "class number (required)",
  subject: "subject name (required)",
  syllabus: "OLD or NEW",
  chapter: "chapter number",
  chapter_title: "chapter name",
  lesson: "lesson number like 1.2",
  lesson_title: "lesson name",
  rest: "leftover text, never shown",
};

const STATEMENT_INFO: Record<string, string> = {
  extensions: 'extensions "mp4", "webm"',
  match: 'match "{teacher} - {class}"',
  let: "let field = expression",
  warn: 'warn "message" when condition',
  reject: 'reject "message" when condition',
};

const fieldOptions: Completion[] = FIELDS.map((f) => ({
  label: f,
  type: "property",
  detail: FIELD_INFO[f],
}));

function complete(ctx: CompletionContext): CompletionResult | null {
  const line = ctx.state.doc.lineAt(ctx.pos);
  const before = line.text.slice(0, ctx.pos - line.from);
  const quotes = (before.match(/(?<!\\)"/g) ?? []).length;

  // Inside a string: offer fields after an opening brace.
  if (quotes % 2 === 1) {
    const m = before.match(/\{\s*([\p{L}_]*)$/u);
    if (!m) return null;
    const isTemplate = /^\s*match\b/.test(line.text);
    const options = isTemplate
      ? [
          ...fieldOptions,
          { label: "_", type: "property", detail: "ignore this text" },
        ]
      : fieldOptions;
    return { from: ctx.pos - m[1].length, options, validFor: /^[\p{L}_]*$/u };
  }

  const word = ctx.matchBefore(/[\p{L}_][\p{L}\p{N}_]*/u);
  if (!word && !ctx.explicit) return null;
  const from = word?.from ?? ctx.pos;

  // First word of a line: a statement.
  if (!before.slice(0, from - line.from).trim()) {
    return {
      from,
      options: STATEMENTS.map((s) => ({
        label: s,
        type: "keyword",
        detail: STATEMENT_INFO[s],
      })),
    };
  }

  // After `let`: only fields can be set.
  if (/^\s*let\s+[\p{L}_]*$/u.test(before)) {
    return { from, options: fieldOptions };
  }

  return {
    from,
    options: [
      ...fieldOptions,
      ...Object.entries(FUNCTIONS).map(([name, sig]) => ({
        label: name,
        type: "function",
        detail: sig,
        apply: `${name}(`,
      })),
      ...WORD_OPERATORS.map((w) => ({ label: w, type: "keyword" })),
      { label: "true", type: "constant" },
      { label: "false", type: "constant" },
    ],
  };
}

/** Converts a 1-based line and character column into a document offset. */
export function offsetOf(doc: Text, line: number, column: number): number {
  const l = doc.line(Math.min(Math.max(line, 1), doc.lines));
  const chars = Array.from(l.text);
  const prefix = chars.slice(0, Math.max(column - 1, 0)).join("");
  return Math.min(l.from + prefix.length, l.to);
}

/** Diagnostics from the real compiler. */
function compilerLinter(check: (src: string) => Promise<unknown>) {
  return linter(
    async (view): Promise<Diagnostic[]> => {
      try {
        await check(view.state.doc.toString());
        return [];
      } catch (e) {
        const err = e as CommandError;
        const doc = view.state.doc;
        const from = offsetOf(doc, err.line ?? 1, err.column ?? 1);
        const lineEnd = doc.lineAt(from).to;
        // Underline the word at the error, or at least one character.
        const word = /^[^\s"]+/.exec(doc.sliceString(from, lineEnd));
        const to = Math.min(from + (word ? word[0].length : 1), lineEnd);
        return [
          {
            from,
            to: Math.max(to, from),
            severity: "error",
            message: err.message ?? String(e),
          },
        ];
      }
    },
    { delay: 300 },
  );
}

const notebookTheme = EditorView.theme({
  "&": {
    backgroundColor: "var(--sheet)",
    color: "var(--ink)",
    fontSize: "15px",
    border: "1px solid var(--line)",
    borderRadius: "6px",
    height: "100%",
  },
  "&.cm-focused": { outline: "3px solid var(--accent)", outlineOffset: "2px" },
  ".cm-scroller": {
    fontFamily: "var(--font-mono)",
    lineHeight: "1.7",
  },
  ".cm-content": { caretColor: "var(--ink)", padding: "8px 0" },
  ".cm-cursor": { borderLeftColor: "var(--ink)", borderLeftWidth: "2px" },
  // Line numbers sit in the notebook margin, left of the red line.
  ".cm-gutters": {
    backgroundColor: "var(--paper)",
    color: "var(--ink-soft)",
    borderRight: "2px solid var(--margin)",
    borderTopLeftRadius: "6px",
    borderBottomLeftRadius: "6px",
  },
  ".cm-activeLine": { backgroundColor: "var(--hl-active-line)" },
  ".cm-activeLineGutter": {
    backgroundColor: "var(--hl-active-line)",
    color: "var(--ink)",
  },
  "&.cm-focused .cm-selectionBackground, .cm-selectionBackground, ::selection":
    {
      backgroundColor: "var(--hl-selection) !important",
    },
  ".cm-matchingBracket": {
    backgroundColor: "var(--hl-capture-bg)",
    outline: "1px solid var(--hl-field)",
  },
  ".cm-tooltip": {
    backgroundColor: "var(--sheet)",
    color: "var(--ink)",
    border: "1px solid var(--line)",
    borderRadius: "6px",
  },
  ".cm-tooltip-autocomplete > ul > li[aria-selected]": {
    backgroundColor: "var(--ink)",
    color: "var(--paper)",
  },
  ".cm-completionDetail": { color: "var(--ink-soft)", marginLeft: "1em" },
  ".cm-diagnostic-error": { borderLeftColor: "var(--accent)" },
});

/** Everything the pattern editor needs. */
export function patternEditorExtensions(
  check: (src: string) => Promise<unknown>,
): Extension[] {
  return [
    lineNumbers(),
    highlightActiveLine(),
    highlightActiveLineGutter(),
    history(),
    bracketMatching(),
    closeBrackets(),
    patternLanguage,
    patternHighlight,
    autocompletion({ override: [complete], icons: false }),
    compilerLinter(check),
    lintGutter(),
    notebookTheme,
    EditorView.lineWrapping,
    keymap.of([
      ...closeBracketsKeymap,
      ...defaultKeymap,
      ...historyKeymap,
      ...completionKeymap,
    ]),
  ];
}
