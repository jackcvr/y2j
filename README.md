# y2j

A simple YAML-to-JSON (and JSON-to-YAML) converter CLI and Rust library.

## Features

- Preserves mapping/object key order in both directions
- Expands YAML anchors, aliases, and merge keys (`<<`)
- Converts multi-document YAML streams (`---`) into a JSON array
- Converts JSON to YAML with `-r` / `--reverse`
- Reads from a file or `stdin`, writes to a file or `stdout`, with configurable JSON indentation (`-i <N>` / `--indent <N>`)

## Building

```bash
# With a local Rust toolchain
cargo build --release

# Or via Docker Compose (runs test checks, then builds debug and release binaries)
docker compose run --rm build
```

Binary output: `target/release/y2j` (and `target/debug/y2j` when built via Docker Compose).

## Debian Package

Build a `.deb` package (`target/debian/y2j_<version>-1_<arch>.deb`) containing the `y2j` binary, man page (`y2j(1)`), README, and license:

```bash
# With a local Rust toolchain and cargo-deb (cargo install cargo-deb)
cargo deb

# Or via Docker Compose (runs test -> build -> deb)
docker compose run --rm deb
```

Install the generated package on Debian/Ubuntu:

```bash
sudo apt install ./target/debian/y2j_*.deb
```

## CLI Usage

```text
y2j [OPTIONS] [INPUT] [OUTPUT]
```

- **`INPUT`** (optional): Path to input file. Reads from `stdin` if omitted or `-`.
- **`OUTPUT`** (optional): Path to output file. Writes to `stdout` if omitted or `-`.
- **`-i`, `--indent <N>`** (alias: `--ident <N>`): Pretty-print JSON using `N` spaces per indentation level, up to 64 (e.g., `-i 2`, `--indent 4`, `--indent=2`).
- **`-r`, `--reverse`**: Convert JSON to YAML instead of YAML to JSON.
- **`-h`, `--help`**: Print help message.
- **`-V`, `--version`**: Print version.

### Examples

```bash
# YAML -> JSON: stdin -> stdout (compact)
echo "name: y2j" | y2j

# YAML -> JSON: stdin -> stdout (2-space or 4-space pretty-printed)
printf "name: y2j\nitems:\n  - 1\n  - 2\n" | y2j -i 2
printf "name: y2j\nitems:\n  - 1\n  - 2\n" | y2j --indent 4

# YAML -> JSON: file -> file
y2j -i 2 config.yaml config.json

# JSON -> YAML: stdin -> stdout / file -> file
echo '{"name":"y2j","items":[1,2]}' | y2j -r
y2j --reverse config.json config.yaml

# stdin -> file
echo "ok: true" | y2j - out.json
```

## Memory Benchmark

Peak memory usage (Maximum Resident Set Size via `/usr/bin/time -v`, median of 5 runs on Linux `x86_64`) converting YAML to compact JSON (both tools produce byte-for-byte identical JSON output):

| Input                                       | Tool | Version | Command | Elapsed | Max RSS |
|---------------------------------------------| --- | --- | --- | ---: | ---: |
| `samples/small.yaml` (17 B, 3 lines)        | `y2j` (musl static) | `0.1.0` | `/app/target/musl/y2j samples/small.yaml` | `0.00 s` | ~0.6 MB (600 KB) |
| `samples/small.yaml` (17 B, 3 lines)        | `y2j` (glibc) | `0.1.0` | `y2j samples/small.yaml` | `0.00 s` | ~2.3 MB (2,360 KB) |
| `samples/small.yaml` (17 B, 3 lines)        | `yq` (Go) | `v4.55.1` | `yq -o=json -I=0 samples/small.yaml` | `0.00 s` | ~16.1 MB (16,496 KB) |
| `samples/large.yaml` (466 KB, 21,009 lines) | `y2j` (musl static) | `0.1.0` | `/app/target/musl/y2j samples/large.yaml` | `0.03 s` | ~11.9 MB (12,156 KB) |
| `samples/large.yaml` (466 KB, 21,009 lines) | `y2j` (glibc) | `0.1.0` | `y2j samples/large.yaml` | `0.02 s` | ~14.2 MB (14,532 KB) |
| `samples/large.yaml` (466 KB, 21,009 lines) | `yq` (Go) | `v4.55.1` | `yq -o=json -I=0 samples/large.yaml` | `0.06 s` | ~52.0 MB (53,228 KB) |

Reproduce using Docker Compose (defaults to `samples/large.yaml`):

```bash
# Compare on samples/large.yaml (stdout discarded to show only time -v stats)
docker compose run --rm -T app >/dev/null
docker compose run --rm -T app-musl >/dev/null
docker compose run --rm -T yq >/dev/null

# Compare on another YAML file
YAML_FILE=samples/small.yaml docker compose run --rm -T app
YAML_FILE=samples/small.yaml docker compose run --rm -T app-musl
YAML_FILE=samples/small.yaml docker compose run --rm -T yq
```

## Verification

```bash
# Run host file-hygiene pre-commit hooks
pre-commit run --all-files

# Rebuild Docker images after Dockerfile changes
docker compose build

# Run all Rust checks (fmt, clippy, unit/integration tests, doc tests, rustdoc)
docker compose run --rm -T test

# Run the full test -> build -> app pipeline
docker compose up
```

## License

Licensed under the MIT License. See [LICENSE](./LICENSE) for details.
