# Match templates

A `match` line describes the shape of a file name, **without its extension**:

```sikshyaa
match "{teacher} - {lesson} - {lesson_title} - {subject} - {class}[ - {rest}]"
```

## Template syntax

| Write                                           | Means                                                           |
| ----------------------------------------------- | --------------------------------------------------------------- |
| `{field}`                                       | Capture text into a [field](/language/fields)                   |
| `{_}`                                           | Capture text and throw it away                                  |
| `[ … ]`                                         | An optional part (may contain captures; may nest)               |
| a space                                         | One **or more** whitespace characters                           |
| other text                                      | That exact text, ignoring letter case (`Class` matches `CLASS`) |
| <code v-pre>{{</code> and <code v-pre>}}</code> | A literal `{` and `}`                                           |
| `{[}` and `{]}`                                 | A literal `[` and `]`                                           |

Captured text is trimmed, so `{teacher} - …` gives `Ram` for `  Ram   - …`.
Spaces inside the braces are allowed: `{ class }`.

### Examples

| Template                          | File name (without `.mp4`) | Result                               |
| --------------------------------- | -------------------------- | ------------------------------------ |
| `Class {class} {subject}`         | `CLASS 8   Social Studies` | class `8`, subject `Social Studies`  |
| `{subject} - {class}`             | `Social Studies - 8`       | class `8`, subject `Social Studies`  |
| `{teacher} - {class} - {subject}` | `Ram-Prasad - 8 - Maths`   | teacher `Ram-Prasad`                 |
| `{class}-{subject}`               | `8 - Maths`                | class `8`, subject `Maths` (trimmed) |
| `{class} - {subject}`             | `8-Maths`                  | does not match: `" - "` needs spaces |
| `{[}Class {class}{]} {subject}`   | `[Class 8] Science`        | class `8`, subject `Science`         |

## How matching works

Matching works like splitting a string, from left to right:

1. Literal text must appear exactly where the template says.
2. A capture takes everything up to the **first** place the literal text after
   it appears.
3. A capture at the very end takes everything that is left.
4. The whole name must be used up.

There is **no backtracking** inside a template. This keeps results
predictable, but it matters when a separator can appear inside a value:

```sikshyaa
match "{subject} {class}"
```

On `Social Studies 8`, `{subject}` stops at the first space, giving
`Social`, and `{class}` gets `Studies 8` — not a number, so the file is
skipped with `class "Studies 8" is not a whole number`. Fixes:

- Put the multi-word field last: `Class {class} {subject}`.
- Use a separator that does not appear in values: `{subject} - {class}`.

Because `" - "` needs a space on each side, a hyphen _inside_ a name is safe:
`{teacher} - {class}` reads `Ram-Prasad - 8` correctly.

Two captures must have some text between them — `{class}{subject}` is an
error, because there is no way to tell where one ends.

## Number checks decide whether a reading fits

A captured `class` or `chapter` must be a whole number and `lesson` a number
like `1.2`. When the text is not, that reading **does not fit** and matching
moves on — to the next optional-part variant, then to the next `match` line.

```sikshyaa
match "{subject} {class}"
match "{class} {subject}"
```

`Maths 8` fits the first line. `8 Maths` does not (`Maths` is not a class
number), so the second line is tried and fits.

## Optional parts

`[ … ]` marks part of the name that may be missing. A template with an
optional part is tried **with** the part first, then **without** it:

```sikshyaa
match "{subject} {class} - {lesson_title}[ ({teacher})]"
```

| File name                      | teacher    | lesson_title |
| ------------------------------ | ---------- | ------------ |
| `Science 9 - Light (Sita Rai)` | `Sita Rai` | `Light`      |
| `Science 9 - Light`            | (empty)    | `Light`      |

Optional parts can nest. With `n` optional parts there are up to 2ⁿ
variants, tried in order "everything included" first; a template may have at
most 6 optional parts.

```sikshyaa
match "{class} {subject}[ ({teacher})[ v{rest}]]"   # tries: all, then without " v…", then without " (…)"
```

Fields inside an optional part do not count as "always captured", so a
required field (`class`, `subject`) must be outside any `[ … ]` (or set with
`let`).

## Ignoring text

`{_}` captures text and throws it away — useful for parts you never need:

```sikshyaa
# "IMG_2041 - Class 8 - Science - Light.mp4"
match "{_} - Class {class} - {subject} - {lesson_title}"
```

To look at the text in rules instead, capture it into
[`rest`](/language/fields#rest).

## Several match lines

A pattern may have any number of `match` lines. For each file they are tried
top to bottom (each with all its optional-part variants), and **the first
that fits wins**:

```sikshyaa
# New names first, then the old style
match "Class {class} - {subject} - {lesson} - {lesson_title}"
match "{class}-{subject}-{lesson_title}"
```

Put the most specific line first. When nothing fits, the file is skipped
with `name does not match …` listing the templates, or — if some line got as
far as checking numbers — the last number problem found, such as
`lesson number "two" is not a number like 1.2`.

## File extensions

The template never includes the extension. Which extensions are read is set
once per pattern with [`extensions`](/language/rules#extensions); the default
is `mp4`, in any letter case. A space before the extension is fine
(`… - 8 .mp4`), since captures are trimmed.

Only the **file name** is matched — never the folder it is in.
