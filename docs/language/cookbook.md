# Cookbook

Complete patterns for common naming schemes. Every example on this page was
run through the real pattern compiler; the tables show what it read. Copy one
into the pattern editor (or a file for
[`sikshyaa-check --pattern`](/reference/cli)) and adapt it.

[[toc]]

## Class – Subject – Lesson

The built-in **Class - Subject - Lesson** preset.

```sikshyaa
# Class 8 - Science - 2.1 - Reflection of Light.mp4
extensions "mp4", "m4v", "webm"
match "Class {class} - {subject} - {lesson} - {lesson_title}"
let chapter_title = "Chapter {chapter}"
```

| File                                                 | class | subject | chapter | chapter_title | lesson | lesson_title        |
| ---------------------------------------------------- | ----- | ------- | ------- | ------------- | ------ | ------------------- |
| `Class 8 - Science - 2.1 - Reflection of Light.webm` | 8     | Science | 2       | Chapter 2     | 2.1    | Reflection of Light |

## Grade, subject, number, title — separated by spaces

The pattern from the [tutorial](/language/#tutorial-your-first-pattern), with
an older naming style as a fallback.

```sikshyaa
# Grade 7 Maths 01 Integers.mp4   (new style)
# 6-Science-Plants.mp4            (old style)
match "Grade {class} {subject} {lesson} {lesson_title}"
match "{class}-{subject}-{lesson_title}"

let chapter_title = "Chapter {chapter}"
let subject = "Mathematics" when subject == "Maths"
warn "grade {class} looks wrong" when class < 1 or class > 12
reject "practice recordings are not lessons" when starts_with(lower(lesson_title), "practice")
```

| File                                  | Result                                                                 |
| ------------------------------------- | ---------------------------------------------------------------------- |
| `Grade 7 Maths 01 Integers.mp4`       | class 7 · Mathematics · chapter 1 "Chapter 1" · lesson 01 "Integers"   |
| `6-Science-Plants.mp4`                | class 6 · Science · chapter 0 · "Plants" (old style; no lesson number) |
| `Grade 6 Science 05 Practice run.mp4` | not shown: _practice recordings are not lessons_                       |

::: tip
`{subject}` here stops at the first space, so this scheme only works for
one-word subjects. That is why the subject is normalised with `let` rather
than written out in the file name.
:::

## Codes with underscores and abbreviations

Names produced by a script or camera, using short codes.

```sikshyaa
# G8_Math_Ch03_L02_Adding_Fractions.mp4
match "G{class}_{subject}_Ch{chapter}_L{rest}_{lesson_title}"

# Build "3.2" from the chapter and the L number.
let lesson = text(chapter) + "." + text(int(rest))
let lesson_title = replace(lesson_title, "_", " ")
let subject = "Mathematics" when subject == "Math"
let subject = "Science" when subject == "Sci"
```

| File                                    | class | subject     | chapter | lesson | lesson_title     |
| --------------------------------------- | ----- | ----------- | ------- | ------ | ---------------- |
| `G8_Math_Ch03_L02_Adding_Fractions.mp4` | 8     | Mathematics | 3       | 3.2    | Adding Fractions |

Note the order of the template: `{lesson_title}` comes last because it
contains underscores itself; every earlier capture stops at the first `_`.

## Unit and lesson numbers in words

```sikshyaa
# English Class 5 Unit 3 Lesson 2 - My Village.mp4
match "{subject} Class {class} Unit {chapter} Lesson {rest} - {lesson_title}"
let lesson = text(chapter) + "." + rest
let chapter_title = "Unit {chapter}"
```

| File                                                 | class                                                       | subject | chapter | chapter_title | lesson | lesson_title |
| ---------------------------------------------------- | ----------------------------------------------------------- | ------- | ------- | ------------- | ------ | ------------ |
| `English Class 5 Unit 3 Lesson 2 - My Village.mp4`   | 5                                                           | English | 3       | Unit 3        | 3.2    | My Village   |
| `English Class 5 Unit 3 Lesson two - My Village.mp4` | not shown: _lesson number "3.two" is not a number like 1.2_ |         |         |               |        |

The final check catches a non-numeric lesson built by `let`, just like a
captured one.

## Nepali file names

Literal text in any script works, and captures keep Devanagari intact.

```sikshyaa
# नेपाली - कक्षा 7 - पाठ 3 - सन्धि.mp4
match "{subject} - कक्षा {class} - पाठ {lesson} - {lesson_title}"
let chapter_title = "पाठ {chapter}"
```

| File                                   | class | subject | chapter | chapter_title | lesson | lesson_title |
| -------------------------------------- | ----- | ------- | ------- | ------------- | ------ | ------------ |
| `नेपाली - कक्षा 7 - पाठ 3 - सन्धि.mp4` | 7     | नेपाली  | 3       | पाठ 3         | 3      | सन्धि        |

Numbers must be written with the digits 0–9 (`कक्षा 7`, not `कक्षा ७`).

## An optional teacher name

```sikshyaa
# Science 9 - Light (Sita Rai).mp4   or   Science 9 - Light.mp4
match "{subject} {class} - {lesson_title}[ ({teacher})]"
```

| File                               | class | subject | lesson_title | teacher  |
| ---------------------------------- | ----- | ------- | ------------ | -------- |
| `Science 9 - Light (Sita Rai).mp4` | 9     | Science | Light        | Sita Rai |
| `Science 9 - Light.mp4`            | 9     | Science | Light        | (none)   |

The optional part is tried first; when the name has no `(`, the variant
without it is used.

## Old and new syllabus from a year

```sikshyaa
# 2081 Class 10 Maths - 1.1 Sets.mp4
match "{rest} Class {class} {subject} - {lesson} {lesson_title}"
reject "the year {rest} is not a number" when not is_int(rest)
let syllabus = "NEW" when int(rest) >= 2080
let syllabus = "OLD" when int(rest) < 2080
```

| File                                 | syllabus | Notes                                     |
| ------------------------------------ | -------- | ----------------------------------------- |
| `2081 Class 10 Maths - 1.1 Sets.mp4` | new      |                                           |
| `2075 Class 10 Maths - 1.1 Sets.mp4` | old      |                                           |
| `old Class 10 Maths - 1.1 Sets.mp4`  | —        | not shown: _the year old is not a number_ |

The `reject` comes first so the `int(rest)` calls below never see a
non-number.

## A folder with only one subject

When the folder itself says what the videos are, set the required fields
with `let`:

```sikshyaa
# Videos in "Class 10 Science\": 2.4 Electric Circuits.mp4
match "{lesson} {lesson_title}"
let class = 10
let subject = "Science"
```

| File                        | class | subject | chapter | lesson | lesson_title      |
| --------------------------- | ----- | ------- | ------- | ------ | ----------------- |
| `2.4 Electric Circuits.mp4` | 10    | Science | 2       | 2.4    | Electric Circuits |

Add one video folder (source) per such folder, each with its own pattern.

## Ignoring a prefix

```sikshyaa
# IMG_2041 - Class 8 - Science - Light.mp4
match "{_} - Class {class} - {subject} - {lesson_title}"
```

| File                                       | class | subject | lesson_title |
| ------------------------------------------ | ----- | ------- | ------------ |
| `IMG_2041 - Class 8 - Science - Light.mp4` | 8     | Science | Light        |

## Square brackets in names

```sikshyaa
# [Class 8] Science - Light.mp4
match "{[}Class {class}{]} {subject} - {lesson_title}"
```

`{[}` and `{]}` are literal brackets; a bare `[` would start an optional part.

## Tidying, checks and drafts

```sikshyaa
match "Class {class} - {subject} - {lesson} - {lesson_title}"

reject "drafts are not shown" when contains(lower(lesson_title), "draft")
warn "class {class} is unusual" when class > 12
let chapter_title = default(chapter_title, "Chapter {chapter}")
let subject = title(subject)
```

| File                                              | Result                                                                       |
| ------------------------------------------------- | ---------------------------------------------------------------------------- |
| `Class 14 - social studies - 2.1 - Maps.mp4`      | class 14 · **Social Studies** · "Chapter 2" · warning: _class 14 is unusual_ |
| `Class 8 - social studies - 2.1 - Maps DRAFT.mp4` | not shown: _drafts are not shown_                                            |

`title()` turns differently-typed subject names into one spelling, so they
group into one book.

## More file types

```sikshyaa
extensions "mp4", ".WEBM", "mkv"
match "Class {class} - {subject} - {lesson_title}"
```

`Class 4 - Art - Colours.webm` is read; `Class 4 - Art - Colours.avi` is
ignored. Extensions are case-insensitive and a leading dot is optional. Check
that the computers can play the format — H.264 MP4 is the safest choice.

## The DLC naming convention

The full built-in preset, with two `match` lines for old and new naming
rules, is explained line by line in [The DLC preset](/language/dlc-preset).
