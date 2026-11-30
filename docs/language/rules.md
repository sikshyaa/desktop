# Rules: let, warn, reject

After a `match` line fits, the pattern's **rules** run from top to bottom.
Each rule is one line and may end with `when <condition>`, in which case it
only runs when the condition is `true`.

```sikshyaa
match "Class {class} - {subject} - {lesson} - {lesson_title}"

let subject = title(subject)                                  # always
let chapter_title = "Chapter {chapter}"                       # always
warn "class {class} is unusual" when class > 12               # sometimes
reject "drafts are not shown" when contains(lower(lesson_title), "draft")
```

Rules and `match` lines may be written in any order — all `match` lines are
tried first, then all rules run in the order written. Putting `match` lines
first is clearest.

## Statements

### `extensions`

```sikshyaa
extensions "mp4", "m4v", "webm"
```

Lists the file extensions to read, without the dot (a leading dot is
allowed and removed). Letter case does not matter. Files with other
extensions are ignored silently — they are not reported as "not shown".
May appear at most once; the default is `extensions "mp4"`.

### `match`

```sikshyaa
match "{class} - {subject}"
```

Describes a file name. At least one is required. See
[Match templates](/language/templates).

### `let`

```text
let <field> = <expression> [when <condition>]
```

Sets a field to the value of an expression. Later rules see the new value.

```sikshyaa
let lesson_title = replace(lesson_title, "_", " ")
let subject = "Mathematics" when subject == "Maths"
let class = class + 1 when syllabus == "OLD"
let lesson = text(chapter) + "." + text(int(rest))
```

Only [fields](/language/fields) can be set — there are no other variables.
Use `rest` as scratch space if you need to keep something for later rules.

### `warn`

```text
warn <message> [when <condition>]
```

Keeps the lesson but adds the message (any expression, turned into text) to
the **Check these names** list on the Library page:

```sikshyaa
warn "no teacher in the name" when teacher == ""
warn "chapter {chapter} has no title" when chapter_title == ""
```

### `reject`

```text
reject <message> [when <condition>]
```

Stops: the file is **not shown**, and the message is listed under
**Not shown**. Later rules do not run.

```sikshyaa
reject "samples are not lessons" when starts_with(lower(lesson_title), "sample")
reject "the year {rest} is not a number" when not is_int(rest)
```

A `reject` without `when` hides every file that reaches it — occasionally
useful at the end of a pattern that has `let` lines for the cases you want.

## Conditions

A `when` condition must be `true` or `false`. Anything else is an error for
that file, e.g. `when class` gives
``pattern line 3: `when` needs true or false, got number "8"``.

Build conditions with [comparisons and logic](/language/expressions#operators):

```sikshyaa
warn "check this" when class < 1 or class > 12
warn "check this" when not (upper(syllabus) in ["OLD", "NEW"])
let teacher = "Unknown" when teacher == "" and subject != "Assembly"
```

## The final check

After the last rule, the field values become a lesson:

1. `class` must be set and be a whole number ≥ 0 (text holding a number,
   like `"10"`, is accepted).
2. `subject` must have been captured or set.
3. `lesson`, if not empty, must be a number like `1.2`.
4. `chapter`, if not set, becomes the whole part of `lesson` (or `0`).
5. `syllabus` must be `OLD`, `NEW` or empty, in any letter case.
6. Text fields accept text or numbers; `true`/`false` and lists are errors.

If any check fails the file is not shown, with a message like
`syllabus "NEWW" must be OLD or NEW` or `class was not set`.

## Errors while running

If a rule fails for a file — dividing by zero, comparing text with a number,
`int("abc")` — that file is not shown, with the message prefixed by the
line number:

```text
pattern line 4: division by zero
pattern line 2: int(): "abc" is not a whole number
```

Other files are not affected. Use conditions to avoid errors on unusual
names, e.g. check `is_int(rest)` before using `int(rest)`. Note that `and`
and `or` stop early, so this is safe:

```sikshyaa
let syllabus = "NEW" when is_int(rest) and int(rest) >= 2080
```
