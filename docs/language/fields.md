# Fields

Patterns speak a fixed vocabulary of **fields**. A `match` template captures
text into them, expressions read them, and `let` sets them. These are the
only names a pattern can use — this keeps patterns readable and means the
app always knows what each value is for.

| Field           | Holds                     | Captured text must be         | When not set                          |
| --------------- | ------------------------- | ----------------------------- | ------------------------------------- |
| `class`         | class / grade number      | a whole number ≥ 0            | **required** — the file is skipped    |
| `subject`       | subject name              | anything                      | **required** — the file is skipped    |
| `syllabus`      | `OLD` or `NEW`            | anything (checked at the end) | new                                   |
| `chapter`       | chapter number            | a whole number ≥ 0            | whole part of `lesson`, otherwise `0` |
| `chapter_title` | chapter name              | anything                      | empty                                 |
| `lesson`        | lesson number, e.g. `1.2` | a number like `1.2` or `3`    | empty                                 |
| `lesson_title`  | lesson name               | anything                      | empty                                 |
| `teacher`       | teacher's name            | anything                      | empty                                 |
| `rest`          | scratch space             | anything                      | empty                                 |

## Required fields

`class` and `subject` are required. The editor rejects a pattern unless every
`match` line captures both (outside `[optional]` parts), or a `let` without
`when` sets them:

```sikshyaa
# Every video in this folder is class 10 Science.
match "{lesson} {lesson_title}"
let class = 10
let subject = "Science"
```

## Number fields

When a template captures `class` or `chapter`, the text must be a whole
number (`8`, `08` and `+8` are all 8). When it captures `lesson`, the text
must be a number like `1.2`, `3`, `01.05` or `1e1`; negative numbers, `NaN`
and `Inf` are not allowed.

If the text is not a number, **that reading does not fit**, and the next
optional-part variant or `match` line is tried. This is what lets several
`match` lines tell file names apart. If nothing fits, the file is skipped with
a message such as `class "eight" is not a whole number`.

Inside expressions, a captured `class` or `chapter` is a **number** and
everything else is **text** (so `class > 8` works, and `lesson` is the text
`"1.10"` — use [`major`/`minor`](/language/functions#major) to do maths with
it).

## `chapter` defaults to the lesson number

If `chapter` is not captured, it is set to the whole part of `lesson` **before
rules run**, so rules can read it:

```sikshyaa
match "{subject} {class} - {lesson} {lesson_title}"
let chapter_title = "Chapter {chapter}"   # "2.3 Magnets" → "Chapter 2"
```

If neither `chapter` nor `lesson` is known, the chapter is `0`.

## `syllabus`

At the end, `syllabus` must be `OLD`, `NEW` (any letter case) or empty
(meaning new). Anything else skips the file with
`syllabus "…" must be OLD or NEW`. To accept other spellings, translate them
with `let` — the [DLC preset](/language/dlc-preset) turns anything unknown into
`NEW` with a warning:

```sikshyaa
warn "syllabus \"{syllabus}\" is not OLD or NEW, treated as NEW" when not (upper(syllabus) in ["OLD", "NEW"])
let syllabus = "NEW" when not (upper(syllabus) in ["OLD", "NEW"])
```

When a class has both, students see two shelves: **New course** and **Old
course**.

## `rest`

`rest` is never shown. Use it to hold a piece of the name you want to look at
in rules — a year, a version number, a trailing note:

```sikshyaa
# "2081 Class 10 Maths - 1.1 Sets.mp4"
match "{rest} Class {class} {subject} - {lesson} {lesson_title}"
let syllabus = "NEW" when int(rest) >= 2080
let syllabus = "OLD" when int(rest) < 2080
```

To throw text away without looking at it, capture it with
[`{_}`](/language/templates#ignoring-text) instead.

## Unset fields

Reading a field that was never captured or set gives empty text `""`. So
`teacher == ""` is a simple test for "no teacher in the name".

## How lessons are grouped

The final values decide where a lesson appears:

- **Class** → **subject + syllabus** → **chapter (number and title)** →
  **lesson**.
- Subjects are grouped by exact spelling: `Maths` and `Mathematics` are two
  subjects.
- Lessons are sorted by lesson number like versions (`1.2` before `1.10`),
  then by title. Lessons without a number come last.
- Two files with the same class, subject, syllabus, chapter, lesson number,
  title and teacher are both shown, with a _same lesson as …_ warning.
