# Patterns

Sikshyaa reads everything it shows (class, subject, chapter, lesson, teacher)
from video **file names**. How a name is read is not hard-coded: each
**source** (a video folder) has a small program, its _pattern_, written in the
Sikshyaa pattern language. Patterns are stored in SurrealDB with the source
and can be edited in the app under **Sources**, with live error checking, a
"try a file name" box and a folder preview.

One source has one pattern. To read the same folder in two ways, add two
sources pointing at it; a file read by both is listed once (by the first
source), with a warning.

## A first pattern

```text
# Class 8 - Science - 2.1 - Reflection of Light.mp4
extensions "mp4", "m4v"
match "Class {class} - {subject} - {lesson} - {lesson_title}"
let chapter_title = "Chapter {chapter}"
warn "no lesson title" when lesson_title == ""
```

## Statements

Each line is one statement. `#` starts a comment.

| Statement                      | Meaning                                                                          |
| ------------------------------ | -------------------------------------------------------------------------------- |
| `extensions "mp4", "webm"`     | File types to read (case-insensitive). Optional; defaults to `"mp4"`. Once only. |
| `match "template"`             | Describes a file name. Several are tried in order; the first that fits wins.     |
| `let field = expr [when cond]` | Sets a field.                                                                    |
| `warn expr [when cond]`        | Keeps the lesson but reports the message on the Library page.                    |
| `reject expr [when cond]`      | Skips the file with the message.                                                 |

After a `match` fits, `let`/`warn`/`reject` run top to bottom.

## Fields

The language has a fixed lexicon of fields:

| Field           | Type               | Notes                                                     |
| --------------- | ------------------ | --------------------------------------------------------- |
| `class`         | whole number       | **Required.**                                             |
| `subject`       | text               | **Required.**                                             |
| `syllabus`      | `OLD`, `NEW` or "" | Any letter case; empty means new.                         |
| `chapter`       | whole number       | Defaults to the whole part of `lesson` (1.2 → 1), else 0. |
| `chapter_title` | text               |                                                           |
| `lesson`        | number like `1.2`  | Kept as written; sorts like a version (1.2 < 1.10).       |
| `lesson_title`  | text               |                                                           |
| `teacher`       | text               |                                                           |
| `rest`          | text               | Scratch field for leftovers; never shown.                 |

Unset fields read as empty text. `class` and `subject` must be captured by
every `match` (outside optional parts) or set by a `let` without `when`; the
editor reports this as an error.

## Templates

A template is the file name without its extension:

- `{field}` captures text into a field; `{_}` captures and discards.
- `[ ... ]` is optional: tried with the part first, then without. Groups may
  nest (up to 6 per template).
- Whitespace matches one or more whitespace characters; letters match in any
  case.
- `{{` and `}}` are literal braces; `{[}` and `{]}` literal brackets.
- Captured text is trimmed.

Matching works like splitting a string: a capture takes everything up to the
**first** place the following text appears, and a capture at the end takes the
rest. Two captures must be separated by some text. There is no backtracking
inside a template: if `class`/`chapter` is not a whole number or `lesson` is
not a number, that reading does not fit and the next one (optional-group
variant or `match` line) is tried. If none fits, the file is skipped with the
reason.

## Expressions

- Literals: `42`, `"text with {field} inside"`, `true`, `false`,
  `["OLD", "NEW"]`
- Arithmetic on numbers: `+ - * / %` (`+` joins text when either side is text)
- Comparison: `== != < <= > >=`; `x in [..]` (membership), `"a" in text`
  (substring)
- Logic: `and`, `or`, `not` (short-circuiting)
- Functions:

| Function                                                 | Result                            |
| -------------------------------------------------------- | --------------------------------- |
| `upper(s)`, `lower(s)`, `trim(s)`, `title(s)`            | text                              |
| `len(s or list)`                                         | number                            |
| `int(s)`, `text(x)`                                      | conversions                       |
| `major("1.10")`, `minor("1.10")`                         | 1, 10                             |
| `is_number(s)`, `is_int(s)`                              | true/false                        |
| `replace(s, from, to)`                                   | text                              |
| `contains(s, x)`, `starts_with(s, x)`, `ends_with(s, x)` | true/false                        |
| `default(x, fallback)`                                   | `fallback` when `x` is empty text |

Runtime errors (e.g. dividing by zero, comparing text with a number) skip the
file with `pattern line N: …`.

## The DLC preset

The **DLC naming convention** preset reproduces the original DLC desktop app's
parser exactly (verified against a port of its legacy parser in the tests):

```text
extensions "mp4"
match "{teacher}-{lesson}-{chapter_title}-{lesson_title}-{subject}-{syllabus}-{class}[-{rest}]"
match "{teacher} - {lesson} - {chapter_title} - {lesson_title} - {subject} - {syllabus} - {class}[ - {rest}]"
warn "syllabus \"{syllabus}\" is not OLD or NEW, treated as NEW" when not (upper(syllabus) in ["OLD", "NEW"])
let syllabus = "NEW" when not (upper(syllabus) in ["OLD", "NEW"])
warn "teacher is empty" when teacher == ""
...
```

The first `match` is the legacy "split on every hyphen" reading, so every
name that worked before means the same thing; the second allows hyphens inside
names (`Ram-Prasad Sharma`, `Mid-term Review`).

On first start, if a `DLC` folder sits next to the executable (or in the
working directory) and there are no sources yet, it is added as a source with
this preset.

## Checking a folder from the command line

`sikshyaa-check` uses the same pattern language and scanner as the app:

```bash
sikshyaa-check "D:\Lessons\DLC"                 # DLC preset
sikshyaa-check -v --pattern my-pattern.txt D:\Videos
sikshyaa-check --test "Class 8 - Science - 2.1 - Light.mp4" --preset simple
sikshyaa-check --presets
sikshyaa-check --print-preset dlc > my-pattern.txt
```

It exits with 1 when any file would be skipped and 2 on errors, so it can be
used in scripts. From the repository: `just check-videos D:/Lessons/DLC`.
