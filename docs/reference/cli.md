# sikshyaa-check

`sikshyaa-check` checks that the videos in a folder are named the way a
pattern expects, **before** the folder is copied to school computers. It
uses exactly the same pattern language and scanner as the app, and needs no
database.

Download it from the [releases page](https://github.com/sikshyaa/desktop/releases)
(`sikshyaa-check-windows-x86_64.exe`, `sikshyaa-check-linux-x86_64`).

## Usage

```text
sikshyaa-check [-v] [--preset NAME | --pattern FILE] [FOLDER]
sikshyaa-check --test "FILE NAME" [--preset NAME | --pattern FILE]
sikshyaa-check --presets
sikshyaa-check --print-preset NAME
```

| Option                | Meaning                                                                                                                        |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| `FOLDER`              | The folder to check (default: `DLC` in the current folder). Sub-folders are included. Unquoted paths with spaces are accepted. |
| `-v`, `--verbose`     | Also list every lesson found, as class → subject → chapter → lesson.                                                           |
| `--preset NAME`       | Use a built-in pattern: `dlc` (default) or `simple`.                                                                           |
| `--pattern FILE`      | Use a pattern program from a text file.                                                                                        |
| `--test NAME`         | Show what the pattern reads from one file name, without a folder.                                                              |
| `--presets`           | List the built-in patterns.                                                                                                    |
| `--print-preset NAME` | Print a built-in pattern, to start your own from.                                                                              |
| `-h`, `--help`        | Show help.                                                                                                                     |

## Exit status

| Status | Meaning                                                                               |
| ------ | ------------------------------------------------------------------------------------- |
| 0      | Every video was read (warnings are allowed).                                          |
| 1      | Some videos would not be shown (or `--test` name was skipped).                        |
| 2      | The check could not run: missing folder, bad option, or the pattern does not compile. |

This makes it usable in scripts, e.g. to stop a copy job when names are
wrong.

## Examples

Check a DLC folder:

```text
> sikshyaa-check "D:\Lessons\DLC"
Warnings (these files are included, but check them):
  Sita - 1 - C - L - Science - NEWW - 9.mp4
      syllabus "NEWW" is not OLD or NEW, treated as NEW

Skipped (these files will NOT appear in the app):
  random video.mp4
      name does not match any of: "{teacher}-{lesson}-…", "{teacher} - {lesson} - …"

Expected file names like:
  {teacher}-{lesson}-{chapter_title}-{lesson_title}-{subject}-{syllabus}-{class}[-{rest}]
  {teacher} - {lesson} - {chapter_title} - {lesson_title} - {subject} - {syllabus} - {class}[ - {rest}]

2 lessons in 2 classes, 1 warnings, 1 skipped
```

Try one name while writing a pattern:

```text
> sikshyaa-check --pattern my-pattern.txt --test "G8_Math_Ch03_L02_Adding_Fractions.mp4"
class:         8
subject:       Mathematics
syllabus:      new
chapter:       3
chapter_title:
lesson:        3.2
lesson_title:  Adding Fractions
teacher:
```

Start a pattern from the DLC preset:

```text
sikshyaa-check --print-preset dlc > my-pattern.txt
```

List every lesson in a folder with your own pattern:

```text
sikshyaa-check -v --pattern my-pattern.txt "E:\Videos"
```

## From the repository

```text
just check-videos D:/Lessons/DLC
just check-videos D:/Videos "--pattern my-pattern.txt -v"
```
