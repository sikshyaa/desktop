# Getting started

Sikshyaa is a desktop app that turns folders of lesson videos into a library
children can browse by class, subject and chapter. It needs no internet.

## Install

Download the installer for your computer from the
[releases page](https://github.com/sikshyaa/desktop/releases):

| Computer | File                                           |
| -------- | ---------------------------------------------- |
| Windows  | `sikshyaa_<version>_x64-setup.exe` (or `.msi`) |
| Linux    | `.deb`, `.rpm` or `.AppImage`                  |

The releases also include the `sikshyaa-check` command-line tool, which
checks a video folder before you copy it to school computers
([details](/reference/cli)).

## Add your videos

There are two ways to get videos into the app.

### The quick way: a `DLC` folder

Put a folder named `DLC` **next to the app's executable** (or in the folder
the app is started from), and name the videos with the
[DLC naming convention](/guide/naming-videos):

```text
Sikshyaa.exe
DLC\
  Arjun Khatiwada - 1.2 - Factorization - Polynomials in Maths - Mathematics - OLD - 8.mp4
  Class 9\Sita Rai - 2.1 - Light - Reflection - Science - NEW - 9.mp4
  ...
```

On first start, when no video folders have been added yet, Sikshyaa adds this
folder automatically. Sub-folders are fine — only file names are read.

### Any folder, any naming scheme

1. Open the app and click **For teachers** (bottom right), then
   **Video folders → Add a folder**.
2. Give it a name and **Choose** the folder.
3. Pick a preset from **Start from a preset…** or write your own
   [pattern](/language/) describing how the files are named.
4. Type one of your file names into **Try a file name** to see what the
   pattern reads, and press **Preview this folder** to scan the whole folder
   without saving.
5. **Save.** The lessons appear on the home screen straight away.

## What happens next

- Children pick their class, then a subject, then press ▶ on a lesson.
  See [Watching lessons](/guide/students).
- When you copy new videos, open **For teachers → Library** and press
  **Look for new videos**. See [For teachers](/guide/teachers).
- If a video does not appear, the Library page says why. See
  [Troubleshooting](/guide/troubleshooting).
