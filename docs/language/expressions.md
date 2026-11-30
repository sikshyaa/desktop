# Expressions

Expressions compute values for `let`, the messages of `warn`/`reject`, and
`when` conditions.

## Values

There are four kinds of value:

| Kind       | Written as                  | Examples                       |
| ---------- | --------------------------- | ------------------------------ |
| text       | in double quotes            | `"NEW"`, `"Chapter {chapter}"` |
| number     | digits (whole numbers only) | `8`, `2080`, `0`               |
| true/false | `true`, `false`             | results of comparisons         |
| list       | `[` … `]`, comma separated  | `["OLD", "NEW"]`, `[1, 2, 3]`  |

Field values are text, except a captured `class` or `chapter`, which are
numbers. Unset fields read as empty text `""`. There are no fractional
numbers; lesson numbers like `1.2` are text — use
[`major`](/language/functions#major) and [`minor`](/language/functions#minor)
to read their parts.

### Text

Text is written in double quotes on one line. Inside it:

| Write                                        | Gives                |
| -------------------------------------------- | -------------------- |
| `\"`                                         | a double quote       |
| `\\`                                         | a backslash          |
| `\n`, `\t`                                   | a new line, a tab    |
| `{field}`                                    | the value of a field |
| <code v-pre>{{</code>, <code v-pre>}}</code> | a literal `{` or `}` |

```sikshyaa
warn "syllabus \"{syllabus}\" is not OLD or NEW"
let chapter_title = "Chapter {chapter}: {chapter_title}"
```

Only **field names** can go inside `{…}` — not expressions. To build text
from a calculation, use `+` and [`text()`](/language/functions#text):

```sikshyaa
let lesson = text(chapter) + "." + text(int(rest))   # not "{chapter}.{int(rest)}"
```

## Operators

From lowest to highest precedence:

| Operators         | Meaning                             | Works on                        |
| ----------------- | ----------------------------------- | ------------------------------- |
| `or`              | either is true (stops early)        | true/false                      |
| `and`             | both are true (stops early)         | true/false                      |
| `not`             | the opposite                        | true/false                      |
| `==` `!=`         | equal / not equal                   | anything                        |
| `<` `<=` `>` `>=` | ordering                            | number–number or text–text      |
| `in`              | in a list, or part of a text        | value `in` list, text `in` text |
| `+` `-`           | add, subtract; `+` also joins text  | numbers (and text for `+`)      |
| `*` `/` `%`       | multiply, divide (whole), remainder | numbers                         |
| `-` (in front)    | negative                            | numbers                         |

Use parentheses to group: `not (class in [9, 10])`.

### Details

- **Equality is exact.** `8 == "8"` is `false`: a number never equals text.
  Compare a captured class with a number (`class == 8`) and text fields with
  text (`subject == "Maths"`). Text comparison is case-sensitive; use
  `lower()` or `upper()` to ignore case: `upper(syllabus) == "OLD"`.
- **Ordering** only compares two numbers or two texts (alphabetically by
  character); `1 < "a"` is an error.
- **`in`** with a list checks membership using `==`:
  `subject in ["Maths", "Mathematics"]`. With text on both sides it checks
  for a part of the text: `"term" in lesson_title`.
- **`+`** adds two numbers. If either side is text, both are joined as text:
  `"Class " + class` gives `"Class 8"`.
- **`/`** divides whole numbers and drops the remainder (`7 / 2` is `3`).
  Dividing by zero is an error.
- Comparisons do not chain: write `class >= 1 and class <= 12`, not
  `1 <= class <= 12`.
- **`and` / `or`** need true/false on both sides and stop as soon as the
  answer is known, so the right side may rely on the left:
  `is_int(rest) and int(rest) > 2000`.

## Common mistakes

| You wrote                | Problem                      | Write instead                     |
| ------------------------ | ---------------------------- | --------------------------------- |
| `when class = 8`         | `=` only appears in `let`    | `when class == 8`                 |
| `when class == "8"`      | number vs text, always false | `when class == 8`                 |
| `"{chapter + 1}"`        | only field names inside `{}` | `text(chapter + 1)`               |
| `when lesson > 2`        | `lesson` is text             | `when major(lesson) > 2`          |
| `when syllabus == "old"` | case-sensitive               | `when upper(syllabus) == "OLD"`   |
| `when 1 <= class <= 12`  | comparisons do not chain     | `when class >= 1 and class <= 12` |
