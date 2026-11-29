# For teachers

Teacher tools live behind the small **For teachers** link at the bottom
right of the student screens, so children do not wander into them.

## Overview

The overview shows how many lessons the library holds and whether any videos
need attention, with links to the two tools below. It also has the
**Appearance** setting:

| Choice            | Meaning                                            |
| ----------------- | -------------------------------------------------- |
| Same as computer  | Follow the computer's light/dark setting (default) |
| Paper (light)     | Warm paper with dark ink                           |
| Blackboard (dark) | Dark slate with chalk-white text                   |

## Library

**Look for new videos** rescans every video folder. Do this after copying
new files. The page then lists:

- **Video folders** with their lesson counts. A folder that is missing (for
  example a USB drive that is not plugged in) is shown as _Folder not found_;
  its lessons simply disappear until it is back.
- **Not shown** — videos whose names do not match their folder's pattern,
  with the reason for each. Children cannot see these.
- **Check these names** — videos that are shown but whose names look like a
  mistake (for example a syllabus written as `NEWW`, or the same lesson in two
  places).

## Video folders

A **video folder** (called a _source_ in the code) is a folder on the computer
plus a [pattern](/language/) that says how the files in it are named. Its
pattern is stored in the app, not in the folder.

- **Add a folder** opens the editor: a name, the folder, and the pattern.
- **Edit** changes any of them; the library is rescanned when you save.
- **Remove** forgets the folder. The video files are never deleted.

One folder has exactly one pattern. If a folder mixes two naming schemes,
either write one pattern with two `match` lines (see
[Match templates](/language/templates#several-match-lines)) or add the same
folder twice with different patterns. A file matched by two entries is shown
once, with a note on the Library page.

### The pattern editor

- Colours show the parts of the pattern; unknown words get a wavy underline.
- Mistakes are marked at the exact spot, with the message underneath.
- Press <kbd>Ctrl</kbd>+<kbd>Space</kbd> for suggestions (fields, functions,
  statements).
- **Try a file name** shows exactly what the pattern reads from a name, or
  why it would not be shown.
- **Preview this folder** scans the folder with the current pattern, without
  saving, and lists the lessons found, the files not shown and the warnings.

Start from a preset and change it, or read the
[pattern language tutorial](/language/).
