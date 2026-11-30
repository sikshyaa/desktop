# Troubleshooting

## A video does not appear

1. Open **For teachers → Library** and press **Look for new videos**.
2. Look under **Not shown**. Each file there has a reason, for example:

   | Message                                        | What to do                                                                                   |
   | ---------------------------------------------- | -------------------------------------------------------------------------------------------- |
   | `name does not match "…"`                      | The name does not have the shape the pattern expects. Rename the file or adjust the pattern. |
   | `class "eight" is not a whole number`          | Write numbers as digits.                                                                     |
   | `lesson number "two" is not a number like 1.2` | Same, for the lesson number.                                                                 |
   | `syllabus "X" must be OLD or NEW`              | Use OLD or NEW (or fix the pattern's `let syllabus`).                                        |
   | `pattern line 4: …`                            | A rule in the pattern failed for this file. See [Errors](/language/errors).                  |

3. If the file is not listed at all, its extension is not one the pattern
   reads (by default only `.mp4`). Add it with
   [`extensions`](/language/rules#extensions).

The full list of messages is in [Errors & messages](/language/errors).

## A whole folder is missing

The Library page shows **Folder not found** when a video folder does not
exist — usually a USB drive that is not plugged in, or plugged in with a
different drive letter. Plug it in and press **Look for new videos**, or edit
the folder's path under **Video folders**.

## A video does not play

The player shows a message when it cannot play a file. Check that the drive
is connected, and that the video is an **H.264 MP4** (other formats may not
play). Re-export the video if needed.

## A lesson shows in the wrong place

Use **Try a file name** in the pattern editor with the exact file name to see
which part ended up in which field. Common causes:

- Chapter and lesson titles swapped in the name (DLC: chapter comes first).
- A separator inside a name. Patterns split at the **first** place the next
  separator appears — see [how matching works](/language/templates#how-matching-works).
- Different spellings of a subject (`Maths` vs `Mathematics`) create two
  subjects. Rename the files, or normalise them in the pattern:
  `let subject = "Mathematics" when subject == "Maths"`.

## Watch progress

Progress is stored per lesson on the computer. It survives restarts and
rescans, but it is tied to the file's location: moving or renaming a video
starts its progress again.
