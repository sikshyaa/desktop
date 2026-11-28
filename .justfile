coverage_threshold := `grep -E '^COVERAGE_THRESHOLD=' .env.example | cut -d '=' -f2`

# Format Rust code
lint-rust:
    cd src-tauri && cargo fmt --all

# Format frontend, docs and config files
prettify:
    pnpx prettier -w src docs *.yaml *.json

# Run the domain tests (only sikshyaa_core is tested)
test:
    cd src-tauri && cargo test -p sikshyaa_core

# Domain test coverage, failing below COVERAGE_THRESHOLD from .env.example
test-coverage:
    cd src-tauri && cargo llvm-cov -p sikshyaa_core --fail-under-lines {{coverage_threshold}}

# Type-check the whole workspace (app, core and CLI)
check:
    cd src-tauri && cargo check --workspace

# Check a video folder's names, e.g. `just check-videos D:/DLC`
check-videos folder="DLC" *args="":
    cd src-tauri && cargo run -q -p sikshyaa-cli -- {{args}} "{{folder}}"
