# Errors & messages

There are two kinds of problem:

- **Pattern errors** — the pattern itself is wrong. The editor underlines the
  exact spot and will not save it; `sikshyaa-check` exits with status 2.
  Messages start with a position: `line 2, column 5: …`.
- **File messages** — the pattern is fine, but a particular file does not fit
  it. The file is listed under **Not shown** (or **Check these names** for
  warnings) on the Library page.

::: v-pre

## Pattern errors

### Structure

| Message                                                                                                               | Fix                                                                                                         |
| --------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| `a pattern needs at least one match "..." line describing the file names`                                             | Add a `match` line.                                                                                         |
| `` `class` is required: capture {class} in every match (outside [optional] parts) or set it with `let class = ...` `` | Capture `{class}` (and `{subject}`) in every `match`, outside `[…]`, or add `let class = …` without `when`. |
| `` `extensions` may only appear once ``                                                                               | Put all extensions on one line: `extensions "mp4", "webm"`.                                                 |
| `"a.b" is not a file extension; write it like "mp4"`                                                                  | No dots, slashes or spaces inside the extension.                                                            |
| ``unknown statement `lett`; expected extensions, match, let, warn or reject``                                         | Check the spelling of the first word on the line.                                                           |
| `expected the end of the line, found …`                                                                               | One statement per line; check for a missing operator or quote.                                              |

### Templates

| Message                                                                                  | Fix                                                                        |
| ---------------------------------------------------------------------------------------- | -------------------------------------------------------------------------- |
| ``unknown field `grade` in template; use one of: teacher, class, … or _ to ignore text`` | Use a field from the [list](/language/fields), or `{_}`.                   |
| `two captures must be separated by some text, otherwise it is unclear where one ends`    | Put a separator between `{a}` and `{b}`.                                   |
| ``field `class` is captured twice``                                                      | Capture each field once per template; use `{_}` or `{rest}` for the other. |
| `` `{` is never closed with `}` ``                                                       | Close the brace, or write `{{` for a literal `{`.                          |
| `` `}` without a matching `{`; write `}}` for a literal brace ``                         | Same, for `}`.                                                             |
| `` `[` is never closed with `]` `` / `` `]` without a matching `[` ``                    | Balance the optional brackets, or write `{[}` / `{]}` for literals.        |
| `empty optional group []`                                                                | Remove `[]`.                                                               |
| `too many optional groups (the limit is 6)`                                              | Split into several `match` lines.                                          |
| `template is empty`                                                                      | Write something between the quotes.                                        |

### Expressions

| Message                                                                       | Fix                                                              |
| ----------------------------------------------------------------------------- | ---------------------------------------------------------------- |
| `` `grade` is not a field; let can set: teacher, class, … ``                  | `let` can only set [fields](/language/fields).                   |
| ``unknown name `grade`; fields are: …``                                       | Only fields, functions, `true` and `false` are names.            |
| ``unknown function `shout`; available: upper, lower, …``                      | See [Functions](/language/functions).                            |
| `upper() takes 1 argument, got 2`                                             | Check the function's arguments.                                  |
| ``expected an expression (use `==` to compare), found `=` ``                  | Use `==` in conditions; `=` only appears in `let`.               |
| ``unknown field `x` in string; fields are: … (write {{ for a literal brace)`` | Only field names go inside `{…}` in text — no expressions.       |
| `` `when` cannot be used here ``                                              | A keyword is in the wrong place, e.g. a missing value before it. |
| `unterminated string`                                                         | Close the double quote on the same line.                         |
| `unknown escape; use \", \\, \n or \t`                                        | Only these backslash escapes exist.                              |
| ``unexpected character `&` ``                                                 | Use `and`, `or`, `not` instead of symbols like `&&`.             |

## File messages

### Not shown

| Message                                                        | Meaning                                                                                                                |
| -------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| `name does not match "Class {class} - {subject}"`              | The name does not have the template's shape (with several `match` lines: `name does not match any of: …`).             |
| `class "eight" is not a whole number`                          | The shape fits, but the class (or `chapter`) is not a number. Same for `lesson number "two" is not a number like 1.2`. |
| `class was not set` / `subject was not set`                    | A required field was empty at the end (e.g. `let class = ""`).                                                         |
| `syllabus "NEWW" must be OLD or NEW`                           | Fix the name, or translate the value with `let syllabus = …`.                                                          |
| `teacher must be text, got true/false true`                    | A `let` put a true/false or list into a text field.                                                                    |
| `pattern line 4: division by zero`                             | A rule failed for this file; the line number points into the pattern.                                                  |
| ``pattern line 2: `when` needs true or false, got number "8"`` | A condition was not true/false — e.g. `when class` instead of `when class > 0`.                                        |
| `pattern line 2: cannot compare number with text`              | e.g. `class < "9"`; compare numbers with numbers.                                                                      |
| `pattern line 3: int(): "abc" is not a whole number`           | Guard with `is_int(...)` first.                                                                                        |
| (your `reject` message)                                        | A `reject` rule matched.                                                                                               |

With `sikshyaa-check --test`, a file with a different extension reports
`the pattern only reads files ending in: mp4`. During a scan such files are
simply ignored.

### Check these names (warnings)

Warnings come from your `warn` rules, plus two the library adds:

| Message                                      | Meaning                                                                  |
| -------------------------------------------- | ------------------------------------------------------------------------ |
| `same lesson as Class 8/…mp4`                | Two files read as exactly the same lesson. Both are shown.               |
| `already listed by source "DLC"; shown once` | Two video folders (sources) found the same file; the first one keeps it. |

### Folder problems

Shown next to a video folder on the Library page:

| Message                                     | Meaning                                                           |
| ------------------------------------------- | ----------------------------------------------------------------- |
| Folder not found — is the drive plugged in? | The folder does not exist right now. Not an error; it is skipped. |
| `not a folder`                              | The path points at a file.                                        |
| `pattern does not compile: line …`          | The stored pattern has an error; edit and fix it.                 |
| `could not read: …` (under Not shown)       | A file or sub-folder could not be read (permissions, bad drive).  |

:::
