//! Command-line argument parsing and execution for `y2j`.

use std::ffi::OsString;
use std::fs;
use std::io::{Read, Write};
use std::path::PathBuf;

use lexopt::prelude::{Long, Short, Value, ValueExt as _};

use crate::error::{Error, Result};
use crate::{MAX_INDENT, json_to_yaml, yaml_to_json};

/// Usage text printed for `-h` / `--help`.
pub const USAGE: &str = "\
y2j - Convert YAML to JSON (or JSON to YAML with -r/--reverse)

USAGE:
    y2j [OPTIONS] [INPUT] [OUTPUT]

ARGS:
    [INPUT]     Input file to read (reads from stdin if omitted or '-')
    [OUTPUT]    Output file to write (writes to stdout if omitted or '-')

OPTIONS:
    -i, --indent <N>    Pretty-print JSON with N spaces per indent level (alias: --ident)
    -r, --reverse       Convert JSON to YAML instead of YAML to JSON
    -h, --help          Print help information
    -V, --version       Print version information
";

/// Parsed command-line action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliAction {
    /// Run conversion with the parsed configuration.
    Run(CliConfig),
    /// Print help text and exit successfully.
    Help,
    /// Print version text and exit successfully.
    Version,
}

/// Configuration for a single `y2j` CLI conversion run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliConfig {
    /// Input file path, or `None` to read from stdin.
    pub input: Option<PathBuf>,
    /// Output file path, or `None` to write to stdout.
    pub output: Option<PathBuf>,
    /// Number of spaces per indentation level for JSON output, or `None` for compact output.
    pub indent: Option<usize>,
    /// When `true`, convert JSON to YAML instead of YAML to JSON.
    pub reverse: bool,
}

/// Parses command-line arguments (excluding `argv[0]`).
///
/// Accepts up to two positional arguments (`[INPUT]` and `[OUTPUT]`), `-r` / `--reverse` for
/// JSON-to-YAML conversion, and `-i <N>` / `--indent <N>` (or `--ident <N>`) for JSON
/// pretty-printing in any position before `--`. Passing `-` as `INPUT` or `OUTPUT` explicitly
/// selects stdin or stdout respectively.
///
/// # Errors
///
/// Returns [`Error::Cli`] if an unknown option, an invalid/missing indent value, conflicting
/// options (`--reverse` with `--indent`), or more than two positional arguments are given.
pub fn parse_args<I, S>(args: I) -> Result<CliAction>
where
    I: IntoIterator<Item = S>,
    S: Into<OsString>,
{
    let mut parser = lexopt::Parser::from_args(args);
    let mut positionals: Vec<Option<PathBuf>> = Vec::with_capacity(2);
    let mut indent: Option<usize> = None;
    let mut reverse = false;

    while let Some(arg) = parser.next().map_err(|err| Error::Cli(err.to_string()))? {
        match arg {
            Short('i') | Long("indent" | "ident") => {
                let spaces: usize = parser
                    .value()
                    .and_then(|val| val.parse())
                    .map_err(|err| Error::Cli(err.to_string()))?;
                if spaces > MAX_INDENT {
                    return Err(Error::Cli(format!(
                        "indent width {spaces} exceeds maximum allowed ({MAX_INDENT})"
                    )));
                }
                indent = Some(spaces);
            }
            Short('r') | Long("reverse") => {
                reverse = true;
            }
            Short('h') | Long("help") => return Ok(CliAction::Help),
            Short('V') | Long("version") => return Ok(CliAction::Version),
            Value(val) => {
                if positionals.len() >= 2 {
                    return Err(Error::Cli(format!(
                        "unexpected extra argument '{}'",
                        val.to_string_lossy()
                    )));
                }
                if val == "-" {
                    positionals.push(None);
                } else {
                    positionals.push(Some(PathBuf::from(val)));
                }
            }
            other => return Err(Error::Cli(other.unexpected().to_string())),
        }
    }

    if reverse && indent.is_some() {
        return Err(Error::Cli(String::from(
            "--indent cannot be used with --reverse",
        )));
    }

    let mut pos_iter = positionals.into_iter();
    Ok(CliAction::Run(CliConfig {
        input: pos_iter.next().flatten(),
        output: pos_iter.next().flatten(),
        indent,
        reverse,
    }))
}

/// Executes a conversion according to `config`, reading from `stdin` and writing to `stdout`
/// when `config.input` or `config.output` is `None`.
///
/// The full input is read before creating or truncating any output file.
///
/// # Errors
///
/// Returns an error if reading input, converting, or writing output fails.
pub fn run<R: Read, W: Write>(config: &CliConfig, mut stdin: R, mut stdout: W) -> Result<()> {
    let input_text = if let Some(path) = &config.input {
        fs::read_to_string(path)?
    } else {
        let mut buf = String::new();
        stdin.read_to_string(&mut buf)?;
        buf
    };

    let mut converted = if config.reverse {
        json_to_yaml(&input_text)?
    } else {
        yaml_to_json(&input_text, config.indent)?
    };
    if !converted.ends_with('\n') {
        converted.push('\n');
    }

    if let Some(path) = &config.output {
        fs::write(path, converted)?;
    } else {
        stdout.write_all(converted.as_bytes())?;
        stdout.flush()?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_no_args_as_stdin_to_stdout() {
        assert_eq!(
            parse_args(Vec::<&str>::new()).unwrap(),
            CliAction::Run(CliConfig {
                input: None,
                output: None,
                indent: None,
                reverse: false,
            })
        );
    }

    #[test]
    fn parses_indent_option_forms_and_positions() {
        let expected = CliAction::Run(CliConfig {
            input: Some(PathBuf::from("in.yaml")),
            output: Some(PathBuf::from("out.json")),
            indent: Some(4),
            reverse: false,
        });
        for flag in ["-i", "--indent", "--ident"] {
            assert_eq!(
                parse_args([flag, "4", "in.yaml", "out.json"]).unwrap(),
                expected
            );
            assert_eq!(
                parse_args(["in.yaml", flag, "4", "out.json"]).unwrap(),
                expected
            );
            assert_eq!(
                parse_args(["in.yaml", "out.json", flag, "4"]).unwrap(),
                expected
            );
        }
        assert_eq!(
            parse_args(["--indent=4", "in.yaml", "out.json"]).unwrap(),
            expected
        );
        assert_eq!(
            parse_args(["--ident=4", "in.yaml", "out.json"]).unwrap(),
            expected
        );
        assert_eq!(
            parse_args(["-i4", "in.yaml", "out.json"]).unwrap(),
            expected
        );
    }

    #[test]
    fn parses_reverse_flag_in_any_position() {
        let expected = CliAction::Run(CliConfig {
            input: Some(PathBuf::from("in.json")),
            output: Some(PathBuf::from("out.yaml")),
            indent: None,
            reverse: true,
        });
        for flag in ["-r", "--reverse"] {
            assert_eq!(parse_args([flag, "in.json", "out.yaml"]).unwrap(), expected);
            assert_eq!(parse_args(["in.json", flag, "out.yaml"]).unwrap(), expected);
            assert_eq!(parse_args(["in.json", "out.yaml", flag]).unwrap(), expected);
        }
    }

    #[test]
    fn supports_dash_and_double_dash() {
        assert_eq!(
            parse_args(["-", "out.json"]).unwrap(),
            CliAction::Run(CliConfig {
                input: None,
                output: Some(PathBuf::from("out.json")),
                indent: None,
                reverse: false,
            })
        );
        assert_eq!(
            parse_args(["--", "-in.yaml", "-out.json"]).unwrap(),
            CliAction::Run(CliConfig {
                input: Some(PathBuf::from("-in.yaml")),
                output: Some(PathBuf::from("-out.json")),
                indent: None,
                reverse: false,
            })
        );
    }

    #[test]
    fn parses_help_version_and_rejects_invalid_args() {
        assert_eq!(parse_args(["-h"]).unwrap(), CliAction::Help);
        assert_eq!(parse_args(["--version"]).unwrap(), CliAction::Version);
        assert!(matches!(parse_args(["-i"]), Err(Error::Cli(_))));
        assert!(matches!(parse_args(["--indent"]), Err(Error::Cli(_))));
        assert!(matches!(parse_args(["-i", "abc"]), Err(Error::Cli(_))));
        assert!(matches!(parse_args(["-i", "-2"]), Err(Error::Cli(_))));
        assert!(matches!(parse_args(["-i", "65"]), Err(Error::Cli(_))));
        assert!(matches!(parse_args(["--indent="]), Err(Error::Cli(_))));
        assert!(matches!(parse_args(["-r", "-i", "2"]), Err(Error::Cli(_))));
        assert!(matches!(parse_args(["--unknown"]), Err(Error::Cli(_))));
        assert!(matches!(
            parse_args(["a.yaml", "b.json", "c.json"]),
            Err(Error::Cli(_))
        ));
    }

    #[test]
    fn run_converts_both_directions() {
        let cfg = CliConfig {
            input: None,
            output: None,
            indent: Some(3),
            reverse: false,
        };
        let mut out = Vec::new();
        run(&cfg, "k: v\n".as_bytes(), &mut out).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), "{\n   \"k\": \"v\"\n}\n");

        let rev = CliConfig {
            input: None,
            output: None,
            indent: None,
            reverse: true,
        };
        let mut yaml_out = Vec::new();
        run(&rev, r#"{"k":"v","n":2}"#.as_bytes(), &mut yaml_out).unwrap();
        assert_eq!(String::from_utf8(yaml_out).unwrap(), "k: v\nn: 2\n");
    }
}
