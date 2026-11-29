# Design system

## Who it is for

Sikshyaa runs on shared school computers in rural and hilly areas. Most
people using it are **children and adults with little or no computer
experience**. Every screen is designed for them first:

- **One obvious thing to do** per screen, and always a big **← Back**.
- **Big targets**: buttons and rows are at least 48 px tall; base text is
  18 px.
- **Icons with words**, never icons alone; nothing that only works on hover.
- **Recognition over reading**: classes and subjects are coloured exercise
  books; each subject keeps the same colour everywhere.
- **Staff tools out of the way**: Library and Video folders sit behind one
  small "For teachers" link, so children do not wander into them.

## The look: an exercise book

The visual language borrows from the school exercise book everyone knows —
flat, calm and a little warm, instead of a generic app dashboard.

| Element        | Light: "Paper"                 | Dark: "Blackboard"          |
| -------------- | ------------------------------ | --------------------------- |
| Page           | warm paper `#faf6ee`           | slate green-black `#1b2420` |
| Sheets (cards) | `#fffdf8` with a 1 px ink line | `#232e29`                   |
| Text           | blue-black ink `#1f2a44`       | chalk `#eeeae0`             |
| Accent         | margin red `#c8402f`           | coral `#ef8a6f`             |
| Done           | green `#2f7d4e`                | `#7fcf98`                   |

- No shadows or gradients; small corner radii (2–6 px).
- Lesson lists are **notebook pages**: a red margin line on the left, lesson
  numbers in the margin, faint ruled lines between rows.
- Classes and subjects are **book covers**: a coloured board, a darker spine
  and a white name label.

The theme follows the computer's light/dark setting unless a teacher picks
one under **For teachers → Appearance**. It is applied before the first paint
(a small script in `src/app.html`) so the screen never flashes.

## Typography

Fonts are bundled (no internet needed) and cover Latin and Devanagari:

- **Mukta** for text (400, 600, 700)
- **Martel** for headings (700, 800)

## Tokens

All colours are CSS variables in `src/routes/layout.css`, exposed to Tailwind
through `@theme inline`, so components use `bg-paper`, `bg-sheet`,
`text-ink`, `text-ink-soft`, `border-line`, `border-rule`, `text-accent`,
`text-done`, `text-warn` and switch theme automatically.

| Utility     | Use                                            |
| ----------- | ---------------------------------------------- |
| `sheet`     | a flat card: border, sheet background, radius  |
| `notebook`  | a sheet with the red margin line               |
| `ruled`     | faint lines between child rows                 |
| `btn`       | primary action (accent background), 48 px tall |
| `btn-quiet` | secondary action, 48 px tall                   |
| `btn-small` | compact action for teacher pages               |
| `back`      | the ← Back link at the top of a page           |
| `label`     | form labels                                    |

The pattern editor's syntax colours are `--hl-*` variables defined for both
themes.

## Components

| Component       | Where                                                         |
| --------------- | ------------------------------------------------------------- |
| `BookCover`     | class and subject tiles                                       |
| `VideoPlayer`   | the player; saves progress every 5 s, on pause and at the end |
| `PatternEditor` | CodeMirror 6 editor for patterns                              |
| `TeacherNav`    | header of the teacher pages                                   |
| `EmptyState`    | friendly "nothing here yet" messages                          |
| `Icon`          | the icon set (simple 24 px stroke icons)                      |

Subject colours come from `coverColor(name)` in `src/lib/covers.ts` — a hash
of the name into eight cover colours, so a subject's colour never changes.
