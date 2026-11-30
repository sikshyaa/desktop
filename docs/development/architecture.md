# Architecture

Sikshyaa is an offline-first desktop video library built with Tauri,
SvelteKit, Rust and SurrealDB. It is a rewrite of the
[DLC desktop app](https://github.com/deerwalkrnd/dlc-desktop-app), with one
big difference: how video file names are read is not hard-coded but written
per source in the [pattern language](/language/).

```text
SvelteKit frontend (src/)
        |  invoke(...)            <video src="media://...">
        v                                  |
Tauri commands + media protocol (src-tauri/src)
        |
        v
sikshyaa_core (src-tauri/core) ----> SurrealDB (sources, watch progress)
        |
        v
video folders (scanned into an in-memory index)

sikshyaa-check CLI (src-tauri/cli) ----> sikshyaa_core (no database)
```

## What is stored, what is derived

- **Stored in SurrealDB**: what users author or accumulate. `source` records
  (name, folder, pattern program) and `progress` records (watch position per
  lesson).
- **Derived on every scan**: the catalogue of classes, subjects, chapters,
  lessons and teachers. The folders are the source of truth, so renamed or
  deleted videos can never leave stale data behind. Scanning thousands of
  files takes milliseconds. Lesson ids are a hash of the file's absolute path,
  so links and progress survive rescans and restarts.

## Parts of the codebase

### `src-tauri/core` (`sikshyaa_core`): domain

No Tauri or frontend code. This is the only crate with tests, and CI requires
90% line coverage for it.

| Module     | Responsibility                                                                       |
| ---------- | ------------------------------------------------------------------------------------ |
| `pattern`  | The pattern language: lexer, parser, `match` templates, evaluator, builtins, presets |
| `catalog`  | `Entry` (what a pattern reads from a name), `Syllabus`, lesson-number rules          |
| `library`  | Scans sources into an immutable `Index`; search; serializable views; CLI report      |
| `progress` | Watch-progress rules (resume, completion, continue watching)                         |
| `media`    | Serves video files with HTTP range support                                           |
| `models`   | `Source` / `NewSource` and their SurrealDB records                                   |
| `app`      | `SikshyaaApp` façade: source CRUD, pattern tools, rescans, queries, progress         |

`SikshyaaApp` owns the SurrealDB connection and the current `Index`
(`RwLock<Arc<Index>>`). Creating, editing or deleting a source triggers a
rescan; `rescan()` can also be called directly.

### Inside the pattern language

```text
source text ── lexer.rs ──> tokens ── parser.rs ──> Program
                                         │            ├─ extensions
                                         │            ├─ templates  (template.rs: expanded alternatives)
                                         │            └─ rules      (ast.rs)
file name ── catalog::split_file_name ──> stem
stem ── templates, in order ──> captures ── typed_env ──> field values
field values ── rules (eval, builtins.rs, value.rs) ──> finish ──> catalog::Entry
```

- `Pattern::compile` does all static checks (required fields, names,
  function arity) so mistakes are reported in the editor, with line and
  column, before anything is saved.
- `Pattern::parse` is a pure function of the file name; it never touches the
  file system. `library::build` walks the folders and calls it per file.
- Presets (`presets.rs`) are ordinary pattern source text, compiled like any
  user pattern.

The editor frontend has its own tokenizer for instant highlighting
(`src/lib/pattern-lang/language.ts`), and the docs have a TextMate grammar
(`docs/.vitepress/sikshyaa.tmLanguage.ts`). Both copy the field and function
lists; the Rust compiler stays the single authority on validity and provides
all diagnostics. See [Working on Sikshyaa](/development/contributing#changing-the-pattern-language).

### `src-tauri/src`: Tauri integration

Startup, managed state, thin `#[tauri::command]` handlers, conversion of
errors into `{ message, line, column }` for the frontend, and the `media://`
protocol that streams lesson videos by id. Only files found by a scan can be
served.

### `src-tauri/cli` (`sikshyaa-check`)

Checks a folder against a pattern before it is copied to school computers.
All logic lives in `sikshyaa_core::library::report`.

### `src/`: SvelteKit frontend

A static single-page app (`adapter-static`, `ssr = false`), built with
Svelte 5 runes and Tailwind CSS 4.

| Path                      | What                                                                                              |
| ------------------------- | ------------------------------------------------------------------------------------------------- |
| `src/lib/api.ts`          | Typed wrappers around every Tauri command; shared types                                           |
| `src/routes/`             | Student pages (`/`, `/class/…`, `/search`) and teacher pages (`/teacher`, `/library`, `/sources`) |
| `src/lib/components/`     | `BookCover`, `VideoPlayer`, `PatternEditor`, `Icon`, …                                            |
| `src/lib/pattern-lang/`   | CodeMirror language, highlighting, autocomplete and linter                                        |
| `src/lib/theme.svelte.ts` | Light/dark theme choice                                                                           |
| `src/routes/layout.css`   | Design tokens (CSS variables) and shared utilities                                                |

Videos are played through `<video src="http://media.localhost/<lesson id>">`
(`convertFileSrc(id, "media")`), handled by the `media` protocol. See the
[design system](/development/design) for the visual language.

## Startup

1. Load `.env`, initialise `tracing`.
2. Open the file-backed SurrealDB at `<app data>/sikshyaa.db` and define the
   `source` and `progress` tables.
3. If there are no sources and a `DLC` folder exists next to the executable
   (or in the working directory), add it with the DLC preset.
4. Scan every source, then register `SikshyaaApp` with `app.manage(...)`.

## Accessing application state from a handler

```rust
#[tauri::command]
fn list_classes(app: tauri::State<'_, SikshyaaApp>) -> Vec<ClassSummary> {
    app.classes()
}
```

Handlers never open another database connection.

## Logging

`tracing` is initialised once before the Tauri builder:

```ini
RUST_LOG=desktop_lib=debug,sikshyaa_core=debug,surrealdb=info
```

## Testing

Only `sikshyaa_core` is tested; CI requires 90% line coverage. See
[Working on Sikshyaa](/development/contributing) for commands and CI.

## Where should new code go?

| Code                                  | Location                      |
| ------------------------------------- | ----------------------------- |
| Pattern language feature or builtin   | `core/src/pattern`            |
| New preset                            | `core/src/pattern/presets.rs` |
| Library behaviour (grouping, sorting) | `core/src/library`            |
| Data shaped for a page                | `core/src/library/views.rs`   |
| Persisted entity                      | `core/src/models` + `app.rs`  |
| Domain error                          | `core/src/error.rs`           |
| Tauri command / protocol / startup    | `src-tauri/src/lib.rs`        |
| Frontend command wrapper and types    | `src/lib/api.ts`              |
| Student or teacher page               | `src/routes/`                 |
| Editor highlighting / completion      | `src/lib/pattern-lang/`       |
