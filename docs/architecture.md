# Architecture

Sikshyaa is an offline-first desktop video library built with Tauri,
SvelteKit, Rust and SurrealDB. It is a rewrite of the
[DLC desktop app](https://github.com/deerwalkrnd/dlc-desktop-app), with one
big difference: how video file names are read is not hard-coded but written
per source in the [pattern language](./patterns.md).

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

## Crates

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

### `src-tauri/src`: Tauri integration

Startup, managed state, thin `#[tauri::command]` handlers, conversion of
errors into `{ message, line, column }` for the frontend, and the `media://`
protocol that streams lesson videos by id. Only files found by a scan can be
served.

### `src-tauri/cli` (`sikshyaa-check`)

Checks a folder against a pattern before it is copied to school computers.
All logic lives in `sikshyaa_core::library::report`.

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

```env
RUST_LOG=desktop_lib=debug,sikshyaa_core=debug,surrealdb=info
```

## Testing and coverage

```bash
just test            # cargo test -p sikshyaa_core
just test-coverage   # cargo llvm-cov -p sikshyaa_core --fail-under-lines $COVERAGE_THRESHOLD
just check           # cargo check --workspace (app + core + CLI)
```

`COVERAGE_THRESHOLD` is read from `.env.example` by both the justfile and CI.
Core tests use the in-memory SurrealDB engine and temporary folders, and never
touch the user's database. The DLC preset is checked against a port of the
original app's parser.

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
