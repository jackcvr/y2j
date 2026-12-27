# AGENTS.md

Instructions for AI coding agents working in this repository.

## Project Overview

- **Crate:** `y2j` (Rust 2024 edition, MSRV 1.85)
- **Purpose:** Simple YAML-to-JSON converter providing the `y2j` CLI executable and Rust library API.
- **Structure:** Library-first crate (`src/lib.rs`) paired with a thin binary entrypoint (`src/main.rs`).

## Commands

Use `pre-commit` on the host for file-hygiene checks (`.pre-commit-config.yaml`) and the Docker Compose `test` service (`Dockerfile` target `tester`) for Rust checks. The `test` and `build` services bind-mount the repository into `/app` and persist Cargo's crate cache in `target/.cargo` (`CARGO_HOME=/app/target/.cargo`). Rebuild images after changing `Dockerfile`:

```bash
# Rebuild Docker images after Dockerfile changes
docker compose build

# Run host file-hygiene pre-commit hooks
pre-commit run --all-files

# Run all Rust checks (fmt, clippy, unit/integration tests, doc tests, rustdoc)
docker compose run --rm -T test

# Build debug and release binaries (target/debug/y2j, target/release/y2j; runs test first)
docker compose run --rm -T build

# Build Debian package (target/debian/y2j_<version>-1_<arch>.deb; runs test and build first)
docker compose run --rm -T deb

# Run the full test -> build -> app / deb pipeline
docker compose up

# One-time setup to install git pre-commit hooks locally
pre-commit install
```

When a local Rust toolchain is installed (or prefixed with `docker compose run --rm -T test` in container-only environments):

```bash
# Type-check quickly without producing binaries
cargo check --all-targets --all-features

# Run the binary
cargo run -- [ARGS]

# Auto-format code (the test service runs --check only)
cargo fmt --all

# Individual CI-equivalent checks
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
cargo test --doc
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
```

## Repository Layout

- `Cargo.toml` — Crate metadata, dependencies, and `[lints]` configuration.
- `rustfmt.toml` / `clippy.toml` — Formatter and linter configuration.
- `.pre-commit-config.yaml` — Host pre-commit file-hygiene hooks.
- `Dockerfile` / `compose.yml` — Containerized `test` (`tester` target: Rust checks), `build` (`builder` target: debug and release builds), `deb` (`packager` target: Debian `.deb` package via `cargo-deb`), and `app` (`runner` target: timed runtime using `/app/target/release` on `PATH`) services.
- `docs/y2j.1` — Man page (`y2j(1)`) installed by the Debian package.
- `src/lib.rs` — Public library API (`yaml_to_json`, `json_to_yaml`, `MAX_INDENT`).
- `src/cli.rs` — CLI argument parser and stream/file runner.
- `src/error.rs` — Crate error types and `Result<T>` alias.
- `src/main.rs` — Thin binary entrypoint.
- `tests/` — Integration tests exercising the library and CLI binary.
- `samples/` — Sample input files used with the `app`, `app-musl`, and `yq` Compose services.
- `.github/workflows/ci.yml` — Continuous integration checks.
- `.github/workflows/release.yml` — Tag-triggered GitHub Release workflow (Linux/macOS binaries and Debian packages).

## Architecture Guidelines

- **Library-first design:** Put reusable logic in `src/lib.rs` and submodules rather than `src/main.rs`. Keep `src/main.rs` focused on CLI/runtime wiring and exit codes.
- **Clear module boundaries:** Prefer small, cohesive modules with minimal public surface area (`pub(crate)` by default unless part of the external API).
- **Error handling:** Return typed `Result` values using `crate::Error`. Never swallow errors silently.

## Rust Coding Standards

- **No `unsafe` code:** `unsafe_code = "forbid"` is enforced in `Cargo.toml`. Do not relax this without explicit approval and a documented `// SAFETY:` invariant.
- **No panics in production paths:** Avoid `.unwrap()`, `.expect()`, `panic!()`, `todo!()`, and `dbg!()` outside tests. Handle errors explicitly with `?` or pattern matching.
- **Strict lints:** `clippy::all` and `clippy::pedantic` are enabled in `Cargo.toml`. Fix lint findings properly instead of adding broad `#[allow(...)]` attributes. If a local `#[expect(...)]` is genuinely needed, include a short `reason = "..."`.
- **Documentation:** All public modules, types, variants, fields, and functions must have `///` doc comments (crate roots use `//!`). Document `# Errors` on fallible public functions and `# Panics` if a function can panic.
- **Formatting:** Always format changes with `cargo fmt --all` using the rules in `rustfmt.toml`. Keep files clean for pre-commit hygiene hooks (LF line endings, trailing newline, no trailing whitespace).
- **Idiomatic Rust:** Prefer borrowing (`&str`, `&[T]`) over unnecessary clones/allocations in function parameters, use inline format args (`format!("{value}")`), and keep functions small and readable.

## Testing Guidelines

- **Unit tests:** Colocate in `#[cfg(test)] mod tests` inside the module under test to cover edge cases and internal invariants.
- **Integration tests:** Place in `tests/` to verify end-to-end Rust API and CLI binary execution.
- **Doc tests:** Include runnable examples in doc comments for key public functions.
- **Every change needs coverage:** Add or update tests whenever adding features or fixing bugs (include a regression test for bug fixes).

## Dependencies

- Prefer the Rust standard library when it cleanly solves the problem.
- Before adding a crate, verify active maintenance, minimal transitive bloat, and license compatibility.
- **Lockfile policy:** Commit `Cargo.lock` for reproducible binary builds.

## Agent Workflow & Definition of Done

1. **Read before editing:** Inspect existing modules, error types, and tests before modifying code.
2. **Keep changes scoped:** Make minimal, focused edits that directly address the task; avoid unrelated refactors.
3. **Preserve quality gates:** Never disable tests, lower lint levels, remove documentation, or bypass/weaken `pre-commit` hooks (e.g., never use `--no-verify`) to make checks pass.
4. **Verify before finishing:**
   - Run host file-hygiene hooks with `pre-commit run --all-files`. If any hook auto-fixes files (such as trailing whitespace or line endings), review the changes and re-run until all hooks pass cleanly.
   - Rebuild Docker images if `Dockerfile` changed (`docker compose build`), then run all Rust checks with `docker compose run --rm -T test` (which runs `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`, `cargo test --doc`, and `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features`). When using a local Rust toolchain instead of Docker, run all five commands directly.
   - Keep the `tester` stage in `Dockerfile` aligned with `.github/workflows/ci.yml` when adding new Rust checks.
   - If `pre-commit`, `docker`, or `cargo` cannot be run in the current environment, state that clearly.

## Project-Specific Notes

- **CLI flags:** The binary supports `-i <N>`, `--indent <N>` (and `--ident <N>` alias) to pretty-print JSON with `N` spaces per indentation level (up to `MAX_INDENT`, 64), `-r` / `--reverse` to convert JSON to YAML, plus `-` for explicit stdin/stdout.
- **YAML-to-JSON invariants:** Key order is preserved via `yaml_serde::Value` serialization; merge keys (`<<`) are expanded; multi-document YAML streams become JSON arrays.
