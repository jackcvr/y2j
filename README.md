# rust-project-template

A modern Rust project template with strict linting, testing structure, CI workflow, and an [`AGENTS.md`](./AGENTS.md) tailored for AI coding agents.

## What's Included

- **Rust 2024 edition** (`Cargo.toml`, MSRV `1.85`)
- **Library + binary layout** (`src/lib.rs`, `src/error.rs`, `src/main.rs`) and integration tests (`tests/integration_test.rs`)
- **Strict quality gates** via `[lints]` in `Cargo.toml`, `clippy.toml`, and `rustfmt.toml` (`unsafe_code = "forbid"`, `missing_docs`, `clippy::pedantic`, no `.unwrap()`/`.expect()` in production code)
- **`AGENTS.md`** with clear conventions, commands, and verification workflow for coding agents
- **GitHub Actions CI** (`.github/workflows/ci.yml`) running format, clippy, tests, doctests, and rustdoc checks

## Quick Start

```bash
# Run the binary
cargo run -- Rust

# Run all quality checks
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
cargo test --doc
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
```

## Using This Template

When creating a new project from this template:

1. **Rename the crate** in `Cargo.toml` (`name`, `description`, `license`, `repository`).
2. **Update crate imports** in `src/main.rs`, `src/lib.rs` (doc examples), and `tests/integration_test.rs` from `rust_project_template` to your new crate name (with underscores).
3. **Choose binary vs. library-only:**
   - For a **binary/app**, keep `src/main.rs` and commit `Cargo.lock`.
   - For a **pure library**, remove `src/main.rs` and uncomment `Cargo.lock` in `.gitignore`.
4. **Customize `AGENTS.md`** with your project's overview, architecture, domain invariants, and any extra build/test commands.
5. **Replace this `README.md`** with documentation for your project.
