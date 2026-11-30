# Functions

The language has 16 built-in functions. Functions that take text also
accept numbers (a number is turned into its digits first), so `upper(class)`
and `len(class)` work.

| Function                                   | Returns    |
| ------------------------------------------ | ---------- |
| [`upper(text)`](#upper)                    | text       |
| [`lower(text)`](#lower)                    | text       |
| [`trim(text)`](#trim)                      | text       |
| [`title(text)`](#title)                    | text       |
| [`replace(text, from, to)`](#replace)      | text       |
| [`text(value)`](#text)                     | text       |
| [`default(value, fallback)`](#default)     | either     |
| [`len(text or list)`](#len)                | number     |
| [`int(text)`](#int)                        | number     |
| [`major(lesson)`](#major)                  | number     |
| [`minor(lesson)`](#minor)                  | number     |
| [`is_int(text)`](#is-int)                  | true/false |
| [`is_number(text)`](#is-number)            | true/false |
| [`contains(text, part)`](#contains)        | true/false |
| [`starts_with(text, start)`](#starts-with) | true/false |
| [`ends_with(text, end)`](#ends-with)       | true/false |

Calling an unknown function, or with the wrong number of arguments, is caught
when the pattern is saved: ``unknown function `shout` ``,
`upper() takes 1 argument, got 2`.

## Text

### upper

`upper(text)` — capital letters.

```sikshyaa
let syllabus = upper(syllabus)           # "old" → "OLD"
```

### lower

`lower(text)` — small letters. Handy for case-insensitive checks.

```sikshyaa
reject "drafts are not shown" when contains(lower(lesson_title), "draft")
```

### trim

`trim(text)` — removes spaces at both ends. (Captured text is already
trimmed; this is for text you build yourself.)

```sikshyaa
let lesson_title = trim(replace(lesson_title, "FINAL", ""))
```

### title

`title(text)` — first letter of every word capital, the rest small. A "word"
is a run of letters and digits.

```sikshyaa
let subject = title(subject)             # "social STUDIES" → "Social Studies"
```

### replace

`replace(text, from, to)` — replaces every occurrence. Case-sensitive.

```sikshyaa
let lesson_title = replace(lesson_title, "_", " ")   # "Adding_Fractions" → "Adding Fractions"
```

### text

`text(value)` — turns any value into text. Use it to build text with `+`:

```sikshyaa
let lesson = text(chapter) + "." + text(int(rest))   # 3 and "02" → "3.2"
```

### default

`default(value, fallback)` — `fallback` if `value` is empty text, otherwise
`value`.

```sikshyaa
let chapter_title = default(chapter_title, "Chapter {chapter}")
let teacher = default(teacher, "Unknown teacher")
```

## Numbers

### len

`len(text or list)` — number of characters (letters, not bytes; `नेपाली` is
6), or number of items in a list.

```sikshyaa
warn "very long title" when len(lesson_title) > 80
```

### int

`int(text)` — reads a whole number, allowing a sign and leading zeros
(`"08"` → 8). Fails for anything else: `int(): "abc" is not a whole number`.
Check with [`is_int`](#is-int) first when unsure.

```sikshyaa
let syllabus = "NEW" when is_int(rest) and int(rest) >= 2080
```

### major

`major(lesson)` — the whole part of a lesson number: `"1.10"` → 1,
`"3"` → 3, `"1e1"` → 10. Fails if the text is not a number like `1.2`.

```sikshyaa
warn "lesson {lesson} is in the wrong chapter" when lesson != "" and major(lesson) != chapter
```

### minor

`minor(lesson)` — the part after the dot, as a number: `"1.10"` → 10,
`"1.2"` → 2, `"3"` → 0. Fails for anything else, including `"1.2.3"`.

```sikshyaa
warn "lesson {lesson} has no part number" when is_number(lesson) and minor(lesson) == 0
```

## Tests

### is_int

`is_int(text)` — `true` if [`int`](#int) would succeed.

```sikshyaa
reject "the year {rest} is not a number" when not is_int(rest)
```

### is_number

`is_number(text)` — `true` if the text is a lesson number like `1.2` (what a
captured `lesson` must look like).

```sikshyaa
let lesson = rest when is_number(rest)
```

### contains

`contains(text, part)` — `true` if `part` appears anywhere in `text`.
Case-sensitive (same as `part in text`).

```sikshyaa
warn "looks like a repeat" when contains(lesson_title, "(copy)")
```

### starts_with

`starts_with(text, start)` — `true` if `text` begins with `start`.

```sikshyaa
reject "samples are not lessons" when starts_with(lower(lesson_title), "sample")
```

### ends_with

`ends_with(text, end)` — `true` if `text` ends with `end`.

```sikshyaa
let lesson_title = replace(lesson_title, " v2", "") when ends_with(lesson_title, " v2")
```
