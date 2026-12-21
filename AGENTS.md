# AGENTS.md

Instructions for AI coding agents working in this repository.

<!--
TEMPLATE NOTE: When creating a new project from this template:
1. Update "Project Overview", "Repository Layout", and "Project-Specific Notes" below.
2. Adjust commands if you convert this repository into a Cargo workspace or library-only crate.
3. Remove this template note once customized.
-->

## Project Overview

- **Crate:** `rust-project-template` (Rust 2024 edition, MSRV 1.85)
- **Purpose:** Starter template for idiomatic Rust applications and libraries.
- **Structure:** Library-first crate (`src/lib.rs`) paired with a thin binary entrypoint (`src/main.rs`).

## Commands

Prefer `pre-commit` as the primary verification entrypoint from the repository root. The Rust hooks in `.pre-commit-config.yaml` run inside the Docker Compose `test` service (`Dockerfile` target `test`), which mounts the repository into `/app` with a cached `target` volume. Rebuild the `test` image after changing `Dockerfile` or dependencies in `Cargo.toml`/`Cargo.lock`:

```bash
# Rebuild the test image after Dockerfile or dependency changes
docker compose build test

# Run all pre-commit hooks (file hygiene + cargo fmt, clippy, test, doc)
pre-commit run --all-files

# Run a single pre-commit hook while iterating
pre-commit run cargo-clippy --all-files
pre-commit run cargo-test --all-files

# Run doc tests (not included in cargo test --all-targets)
docker compose run --rm -T test cargo test --doc

# One-time setup to install git pre-commit hooks locally
pre-commit install
```

When a local Rust toolchain is installed (or prefixed with `docker compose run --rm -T test` in container-only environments):

```bash
# Type-check quickly without producing binaries
cargo check --all-targets --all-features

# Run the binary
cargo run -- [ARGS]

# Auto-format code (the pre-commit hook runs --check only)
cargo fmt --all

# Individual CI-equivalent checks
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
cargo test --doc
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
```

## Repository Layout

- `Cargo.toml` — Crate metadata, dependencies, and workspace/crate `[lints]` configuration.
- `rustfmt.toml` / `clippy.toml` — Formatter and linter configuration.
- `.pre-commit-config.yaml` — Pre-commit hooks (file hygiene and Dockerized `cargo fmt`, `clippy`, `test`, and `doc` checks).
- `Dockerfile` / `compose.yml` — Containerized `test` (toolchain + checks) and `app` (release runtime) environments.
- `src/lib.rs` — Public library API and core logic (keep business logic here).
- `src/error.rs` — Crate error types and `Result<T>` alias.
- `src/main.rs` — Thin binary entrypoint (argument parsing, I/O, exit codes only).
- `tests/` — Integration tests exercising the public API as an external consumer.
- `.github/workflows/ci.yml` — Continuous integration checks.

## Architecture Guidelines

- **Library-first design:** Put reusable logic in `src/lib.rs` and submodules rather than `src/main.rs`. Keep `src/main.rs` focused on CLI/runtime wiring and exit codes.
- **Clear module boundaries:** Prefer small, cohesive modules with minimal public surface area (`pub(crate)` by default unless part of the external API).
- **Error handling:** Return typed `Result` values using `crate::Error` (or `thiserror` for structured library errors / `anyhow` at binary boundaries if added). Never swallow errors silently.

## Rust Coding Standards

- **No `unsafe` code:** `unsafe_code = "forbid"` is enforced in `Cargo.toml`. Do not relax this without explicit approval and a documented `// SAFETY:` invariant.
- **No panics in production paths:** Avoid `.unwrap()`, `.expect()`, `panic!()`, `todo!()`, and `dbg!()` outside tests. Handle errors explicitly with `?` or pattern matching.
- **Strict lints:** `clippy::all` and `clippy::pedantic` are enabled in `Cargo.toml`. Fix lint findings properly instead of adding broad `#[allow(...)]` attributes. If a local `#[expect(...)]` is genuinely needed, include a short `reason = "..."`.
- **Documentation:** All public modules, types, variants, fields, and functions must have `///` doc comments (crate roots use `//!`). Document `# Errors` on fallible public functions and `# Panics` if a function can panic.
- **Formatting:** Always format changes with `cargo fmt --all` using the rules in `rustfmt.toml`. Keep files clean for pre-commit hygiene hooks (LF line endings, trailing newline, no trailing whitespace).
- **Idiomatic Rust:** Prefer borrowing (`&str`, `&[T]`) over unnecessary clones/allocations in function parameters, use inline format args (`format!("{value}")`), and keep functions small and readable.

## Testing Guidelines

- **Unit tests:** Colocate in `#[cfg(test)] mod tests` inside the module under test to cover edge cases and internal invariants.
- **Integration tests:** Place in `tests/` to verify end-to-end public API behavior.
- **Doc tests:** Include runnable examples in doc comments for key public functions.
- **Every change needs coverage:** Add or update tests whenever adding features or fixing bugs (include a regression test for bug fixes).

## Dependencies

- Prefer the Rust standard library when it cleanly solves the problem.
- Before adding a crate, verify active maintenance, minimal transitive bloat, and license compatibility.
- **Lockfile policy:** Commit `Cargo.lock` for binary/application projects (required by `cargo fetch --locked` in `Dockerfile`); ignore `Cargo.lock` for pure library crates (toggle in `.gitignore` and adjust `Dockerfile` accordingly).

## Agent Workflow & Definition of Done

1. **Read before editing:** Inspect existing modules, error types, and tests before modifying code.
2. **Keep changes scoped:** Make minimal, focused edits that directly address the task; avoid unrelated refactors.
3. **Preserve quality gates:** Never disable tests, lower lint levels, remove documentation, or bypass/weaken `pre-commit` hooks (e.g., never use `--no-verify`) to make checks pass.
4. **Verify with `pre-commit` before finishing:**
   - Rebuild the `test` container if `Dockerfile` or dependencies in `Cargo.toml`/`Cargo.lock` changed (`docker compose build test`), then run `pre-commit run --all-files`.
   - If any hook auto-fixes files (such as trailing whitespace or line endings), review the changes and re-run `pre-commit run --all-files` until all hooks pass cleanly.
   - Run doc tests (`docker compose run --rm -T test cargo test --doc` or `cargo test --doc`) since `cargo test --all-targets` does not run doc tests.
   - Keep `.pre-commit-config.yaml` aligned with `.github/workflows/ci.yml` when adding new checks or config files.
   - If `pre-commit`, `docker`, or `cargo` cannot be run in the current environment, state that clearly.

## Project-Specific Notes

<!--
Add domain-specific details for downstream projects here:
- Key architectural invariants and data flow
- Required environment variables, fixtures, or local services
- Performance constraints or compatibility targets (e.g., MSRV, `no_std`, WASM)
- Known gotchas or areas requiring extra care
-->

- None yet (customize this section after initializing a new project from this template).
