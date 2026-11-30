# Naming DLC videos

This page is for content teams producing videos for the **DLC naming
convention** — the [preset](/language/dlc-preset) Sikshyaa uses by default,
compatible with the original DLC desktop app. If your videos use another
scheme, write a [pattern](/language/) for it instead.

## The format

```text
TEACHER - LESSON NO - CHAPTER TITLE - LESSON TITLE - SUBJECT - SYLLABUS - CLASS.mp4
```

| Part          | Example                        | Notes                                                         |
| ------------- | ------------------------------ | ------------------------------------------------------------- |
| Teacher       | `Arjun Khatiwada`              | Shown under each lesson and on the search page.               |
| Lesson number | `1.2`                          | The part before the dot is the **chapter number**.            |
| Chapter title | `Factorization of Polynomials` | Lessons with the same chapter number and title are grouped.   |
| Lesson title  | `Polynomials in Maths`         |                                                               |
| Subject       | `Mathematics`                  | Spell it the same way (including capitals) on every file.     |
| Syllabus      | `OLD` or `NEW`                 | Any letter case. Anything else counts as new, with a warning. |
| Class         | `8`                            | A whole number.                                               |

Example:

```text
Arjun Khatiwada - 1.2 - Factorization of Polynomials - Polynomials in Maths - Mathematics - OLD - 8.mp4
```

This appears as **Class 8 → Mathematics (old course) → Chapter 1:
Factorization of Polynomials → 1.2 Polynomials in Maths**.

::: warning The third part is the chapter, the fourth is the lesson
The chapter title comes **before** the lesson title.
:::

## Rules and tips

- **Separate parts with a hyphen with a space on each side** (`" - "`). A
  hyphen _inside_ a name is fine without spaces: `Ram-Prasad Sharma`,
  `Mid-term Review`.
- Lesson numbers sort like versions: `1.1, 1.2, … 1.9, 1.10, 2.1`. You do not
  need `1.01`.
- **Folders do not matter.** Organise the folder however you like, e.g.
  `DLC\Class 8\Science\…`. Only the file name is read.
- The extension can be `.mp4` or `.MP4`, and a space before it (`8 .mp4`) is
  fine.
- Anything after the class number (`… - 8 - final.mp4`) is ignored, with a
  warning.
- Use H.264 MP4 video, which almost every phone, camera and editor produces.

## Check before copying

Run [`sikshyaa-check`](/reference/cli) on the folder before it goes to a
school:

```text
sikshyaa-check "D:\Lessons\DLC"
```

It lists every file that would not be shown and why, and exits with status 1
if there are any.
