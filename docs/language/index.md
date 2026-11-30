# The pattern language

Sikshyaa reads everything it shows — class, subject, chapter, lesson,
teacher — from video **file names**. How a name is read is not built into the
app. Each video folder has a _pattern_: a short program in the Sikshyaa
pattern language that describes its naming scheme.

```sikshyaa
# Class 8 - Science - 2.1 - Reflection of Light.mp4
extensions "mp4", "m4v"
match "Class {class} - {subject} - {lesson} - {lesson_title}"
let chapter_title = "Chapter {chapter}"
warn "this lesson has no title" when lesson_title == ""
```

A pattern has three kinds of lines:

| Line                                 | Purpose                                               | Page                                   |
| ------------------------------------ | ----------------------------------------------------- | -------------------------------------- |
| `extensions "mp4", …`                | Which file types to read                              | [Rules](/language/rules#extensions)    |
| `match "…"`                          | The shape of a file name, with `{fields}` to pick out | [Match templates](/language/templates) |
| `let` / `warn` / `reject` … `when …` | Fix up values, flag mistakes, skip files              | [Rules](/language/rules)               |

The fields form a fixed vocabulary the app understands — `class`, `subject`,
`syllabus`, `chapter`, `chapter_title`, `lesson`, `lesson_title`, `teacher`
and the scratch field `rest`. See [Fields](/language/fields).

## How a file is read

For every file in the folder (including sub-folders):

1. **Extension.** Files whose extension is not listed in `extensions`
   (default: `mp4`) are ignored silently.
2. **Match.** The file name without its extension is compared with each
   `match` line, top to bottom. The first one that fits fills in the fields.
   If none fits, the file is **not shown**, and the Library page says why.
3. **Rules.** `let`, `warn` and `reject` lines run top to bottom.
4. **Check.** The final values are checked (`class` must be a whole number,
   `syllabus` must be `OLD`/`NEW`, …) and the file becomes a lesson.

Only the file name is read; folder names are ignored.

## Tutorial: your first pattern

Suppose a school's videos look like this:

```text
Grade 6 Science 03 Plants and Animals.mp4
Grade 6 Science 04 Living Things.mp4
Grade 7 Maths 01 Integers.mp4
```

### Step 1 — describe the shape

Copy one file name, drop the extension, and replace each part you care about
with a field in braces:

```sikshyaa
match "Grade {class} {subject} {lesson} {lesson_title}"
```

Read it like a sentence: the literal word `Grade`, then the class, then the
subject, then the lesson number, then the rest is the lesson title.

Try `Grade 6 Science 03 Plants and Animals.mp4` in **Try a file name**:

| Field          | Value                |
| -------------- | -------------------- |
| `class`        | `6`                  |
| `subject`      | `Science`            |
| `lesson`       | `03`                 |
| `chapter`      | `3`                  |
| `lesson_title` | `Plants and Animals` |

`chapter` was filled in automatically from the lesson number. Spaces in a
template match one or more spaces, and `Grade` matches `GRADE` or `grade` too.

::: tip How each field ends
Each capture stops at the **first** place the text after it appears. Here
`{subject}` stops at the first space — so a subject with a space in its name
(`Social Studies`) would not work with this template. Use a clearer separator
like `" - "` in such names, or put the multi-word field last. See
[how matching works](/language/templates#how-matching-works).
:::

### Step 2 — fix up values

The lessons all sit in "Chapter 3", "Chapter 4", … with no chapter titles.
Give them one, and spell out a short subject name:

```sikshyaa
match "Grade {class} {subject} {lesson} {lesson_title}"
let chapter_title = "Chapter {chapter}"
let subject = "Mathematics" when subject == "Maths"
```

`let` sets a field. `"Chapter {chapter}"` puts the value of a field into the
text. `when …` makes a line conditional.

### Step 3 — catch mistakes

Flag suspicious names without hiding the lesson, and hide files that should
never be shown:

```sikshyaa
match "Grade {class} {subject} {lesson} {lesson_title}"
let chapter_title = "Chapter {chapter}"
let subject = "Mathematics" when subject == "Maths"
warn "grade {class} looks wrong" when class < 1 or class > 12
reject "practice recordings are not lessons" when starts_with(lower(lesson_title), "practice")
```

`warn` keeps the lesson but lists the message on the Library page. `reject`
hides the file and shows the message instead.

### Step 4 — more than one naming scheme

Older videos named `6-Science-Plants.mp4` can live in the same folder. Add a
second `match`; the first one that fits wins:

```sikshyaa
match "Grade {class} {subject} {lesson} {lesson_title}"
match "{class}-{subject}-{lesson_title}"
```

### Step 5 — save and check

Press **Preview this folder** to run the pattern on every file, then **Save**.
The [cookbook](/language/cookbook) has many more complete patterns to start
from.

## Where to go next

- [Fields](/language/fields) — the vocabulary, types and defaults
- [Match templates](/language/templates) — captures, optional parts, exact matching rules
- [Rules](/language/rules) and [Expressions](/language/expressions) — the programming side
- [Functions](/language/functions) — every built-in function, with examples
- [Errors & messages](/language/errors) — what each message means and how to fix it
- [Grammar](/language/grammar) — the formal definition
