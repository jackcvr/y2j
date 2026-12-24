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
cargo build --release
```

Binary output: `target/release/y2j`.

## CLI Usage

```text
y2j [OPTIONS] [INPUT] [OUTPUT]
```

- **`INPUT`** (optional): Path to input file. Reads from `stdin` if omitted or `-`.
- **`OUTPUT`** (optional): Path to output file. Writes to `stdout` if omitted or `-`.
- **`-i`, `--indent <N>`** (alias: `--ident <N>`): Pretty-print JSON using `N` spaces per indentation level (e.g., `-i 2`, `--indent 4`, `--indent=2`).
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

## Verification

```bash
# Rebuild Docker test image after Dockerfile or dependency changes
docker compose build test

# Run all pre-commit hooks (hygiene, fmt, clippy, test, doc)
pre-commit run --all-files

# Run doc tests
docker compose run --rm -T test cargo test --doc
```

## License

Licensed under the MIT License. See [LICENSE](./LICENSE) for details.
