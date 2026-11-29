# Working on Sikshyaa

## Setup

You need:

- [Rust](https://rustup.rs) (stable) with `rustfmt` and `llvm-tools-preview`
- [Node.js](https://nodejs.org) 24 and [pnpm](https://pnpm.io) 11
- The [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for
  your OS (on Linux: `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, …)
- Optional: [`just`](https://github.com/casey/just) and
  [`cargo-llvm-cov`](https://github.com/taiki-e/cargo-llvm-cov) (0.9 or newer)

```bash
pnpm install
cp .env.example .env      # RUST_LOG etc.
pnpm tauri dev            # run the app with hot reload
```

## Everyday commands

| Command                    | Does                                                     |
| -------------------------- | -------------------------------------------------------- |
| `pnpm tauri dev`           | Run the app (frontend hot-reloads)                       |
| `pnpm tauri build`         | Build installers into `src-tauri/target/release/bundle/` |
| `pnpm check`               | Type-check the frontend (`svelte-check`)                 |
| `pnpm docs:dev`            | Serve these docs locally                                 |
| `pnpm docs:build`          | Build the docs (what the deploy workflow runs)           |
| `just test`                | Run the domain tests (`cargo test -p sikshyaa_core`)     |
| `just test-coverage`       | Domain coverage, failing below `COVERAGE_THRESHOLD`      |
| `just check`               | `cargo check --workspace` (app, core and CLI)            |
| `just lint-rust`           | `cargo fmt --all`                                        |
| `just prettify`            | Prettier on frontend, docs and config                    |
| `just check-videos FOLDER` | Run `sikshyaa-check` on a folder                         |

## Tests and coverage

Only the domain crate, `sikshyaa_core`, is tested. The Tauri layer and the
CLI are kept thin on purpose. Core tests use the in-memory SurrealDB engine
and temporary folders, so they never touch your real database.

CI enforces line coverage of at least `COVERAGE_THRESHOLD` (in
`.env.example`, currently **90**) for the core crate. Run it locally with
`just test-coverage`. If `cargo llvm-cov` reports stale files or 0%, delete
`src-tauri/target/llvm-cov-target` and run it again.

## CI

| Workflow          | When                         | Checks                                                                                                                    |
| ----------------- | ---------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| `pr.yml`          | every pull request           | `cargo fmt --check`, `cargo check --workspace --all-targets`, core tests, core coverage ≥ threshold; Prettier; docs build |
| `deploy-docs.yml` | push to `main` touching docs | builds and publishes these docs to GitHub Pages                                                                           |
| `release.yml`     | push to `main`               | tags a release, builds installers (Windows, Linux) and the `sikshyaa-check` binaries                                      |

To run the PR checks locally before pushing:

```bash
cd src-tauri
cargo fmt --all -- --check
mkdir -p ../build && cargo check --workspace --all-targets
cargo test -p sikshyaa_core
cargo llvm-cov -p sikshyaa_core --fail-under-lines 90
cd ..
pnpm install --frozen-lockfile
pnpm exec prettier --check .
pnpm docs:build
```

On Windows, Prettier may report files only because git checked them out with
CRLF line endings; CI checks out with LF. `prettier --check --end-of-line
auto .` ignores that difference.

## Tauri package versions

`pnpm tauri build` refuses to run when a Tauri Rust crate and its npm package
are on different minor versions (e.g. `tauri-plugin-dialog 2.7` with
`@tauri-apps/plugin-dialog 2.8`). When upgrading, bump both sides together:

| Rust crate            | npm package                 |
| --------------------- | --------------------------- |
| `tauri`               | `@tauri-apps/api`           |
| `tauri-plugin-dialog` | `@tauri-apps/plugin-dialog` |
| `tauri-plugin-opener` | `@tauri-apps/plugin-opener` |

`pnpm tauri info` shows all versions side by side.

## Changing the pattern language

The compiler in `src-tauri/core/src/pattern/` is the source of truth. When
you add or rename a **field**, **function**, **keyword** or **statement**:

1. Implement it in the core (`ast.rs`, `builtins.rs`, `parser.rs`, `mod.rs`)
   with tests; keep coverage above the threshold.
2. Update the editor's word lists and completions in
   `src/lib/pattern-lang/language.ts` and `editor.ts`.
3. Update the docs grammar in `docs/.vitepress/sikshyaa.tmLanguage.ts`.
4. Update the frontend types in `src/lib/api.ts` if `Entry` changes.
5. Document it: [Fields](/language/fields), [Functions](/language/functions),
   [Grammar](/language/grammar), and the editor's "How patterns work" box.
6. If it affects existing names, check that the
   [DLC preset](/language/dlc-preset) compatibility test still passes.

Adding a **preset** only needs a new entry in `presets.rs` (and `ALL`); the
`every_preset_compiles` test checks it.

## Writing docs

::: v-pre

The docs are [VitePress](https://vitepress.dev) pages in `docs/`. Two things
to know:

- **Double braces.** VitePress treats `{{ … }}` in Markdown
  as a Vue expression — even inside inline code — and the build fails. Fenced
  code blocks are safe. In running text, write
  `<code v-pre>{{</code>`, or wrap a whole section in `::: v-pre … :::`.
- **Pattern examples** use ` ```sikshyaa ` fences for highlighting. Check
  every example with `sikshyaa-check --pattern file.txt --test "name.mp4"`
  before publishing.

:::
