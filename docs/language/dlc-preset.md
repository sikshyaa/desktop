# The DLC preset

The **DLC naming convention** preset reads the names used by the Deerwalk
Learning Center, exactly the way the original DLC desktop app read them. It
is the pattern used for the `DLC` folder added on first start, and the
default for `sikshyaa-check`. Content teams can read
[Naming DLC videos](/guide/naming-videos) instead; this page explains the
pattern itself.

```sikshyaa
# Deerwalk Learning Center naming convention:
#   TEACHER - LESSON NO - CHAPTER TITLE - LESSON TITLE - SUBJECT - OLD|NEW - CLASS.mp4
# e.g. Arjun Khatiwada - 1.2 - Factorization - Polynomials in Maths - Mathematics - OLD - 8.mp4
extensions "mp4"

# Older releases split names on every hyphen; that reading is tried first so
# every name that used to work still means the same thing.
match "{teacher}-{lesson}-{chapter_title}-{lesson_title}-{subject}-{syllabus}-{class}[-{rest}]"
# Otherwise split on " - " only, so names may contain hyphens (Ram-Prasad, Mid-term).
match "{teacher} - {lesson} - {chapter_title} - {lesson_title} - {subject} - {syllabus} - {class}[ - {rest}]"

warn "syllabus \"{syllabus}\" is not OLD or NEW, treated as NEW" when not (upper(syllabus) in ["OLD", "NEW"])
let syllabus = "NEW" when not (upper(syllabus) in ["OLD", "NEW"])
warn "teacher is empty" when teacher == ""
warn "chapter title is empty" when chapter_title == ""
warn "lesson title is empty" when lesson_title == ""
warn "subject is empty" when subject == ""
warn "extra part(s) after the class number were ignored: {rest}" when rest != ""
```

## Line by line

**`extensions "mp4"`** — only `.mp4` files (any letter case).

**First `match`: the legacy reading.** The original app split every name on
each `-`. In this template every separator is a bare `-`, and each capture
stops at the first hyphen, so it reproduces that split exactly. Captures are
trimmed, so `Arjun Khatiwada - 1.2 - …` and `Arjun Khatiwada-1.2-…` read the
same. `[-{rest}]` collects anything after the class (`… - 8 - final`), which
the original app ignored.

**Second `match`: hyphens inside names.** When the first reading does not
fit — typically because a name contains a hyphen, so the parts shift and the
lesson number or class is not a number — the second template splits only on
`" - "` (a hyphen with spaces), so `Ram-Prasad Sharma` and `Mid-term Review`
survive.

Example: `Ram-Prasad Sharma - 2.1 - Light - Mid-term Review - Science - NEW - 9.mp4`

| Reading | teacher             | lesson          | Fits?                    |
| ------- | ------------------- | --------------- | ------------------------ |
| first   | `Ram`               | `Prasad Sharma` | no — not a lesson number |
| second  | `Ram-Prasad Sharma` | `2.1`           | yes                      |

**Syllabus.** `OLD` in any case means old; `NEW` or empty means new. Anything
else (`NEWW`) is accepted as new with a warning — the `warn` runs before the
`let` so the message can show the original value.

**Warnings.** Empty parts are allowed but flagged, as are extra parts after
the class number.

`chapter` is never captured: it defaults to the whole part of the lesson
number (`1.2` → chapter 1).

## Compatibility guarantee

The preset is tested against a line-for-line port of the original app's
parser on a corpus of real and unusual names (spacing variations, `+1.5`,
`1e1`, empty parts, Devanagari, extra trailing parts). Whenever the original
accepted a name, the preset reads the same teacher, lesson number, chapter,
titles, subject, syllabus and class.

Two deliberate differences, both carried over from version 2 of the
original app:

- `old` / `Old` mean the **old** syllabus (version 1 treated them as new).
- Lesson numbers that are `NaN`, `Inf` or negative are rejected.

## Starting your own from it

```text
sikshyaa-check --print-preset dlc > my-pattern.txt
```

or choose **Start from a preset… → DLC naming convention** in the pattern
editor, then edit.
