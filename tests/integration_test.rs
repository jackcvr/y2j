//! Integration tests for the `y2j` CLI binary and library.

use std::env;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

use y2j::{Error, json_to_yaml, yaml_to_json};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new(prefix: &str) -> Self {
        let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = env::temp_dir().join(format!("y2j-{prefix}-{}-{id}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn bin_path() -> &'static str {
    env!("CARGO_BIN_EXE_y2j")
}

#[test]
fn library_converts_yaml_and_reports_errors() {
    assert_eq!(
        yaml_to_json("service: api\nport: 8080\n", None).unwrap(),
        r#"{"service":"api","port":8080}"#
    );
    assert_eq!(
        yaml_to_json("service: api\n", Some(4)).unwrap(),
        "{\n    \"service\": \"api\"\n}"
    );
    assert!(matches!(
        yaml_to_json("bad: [1, 2", None),
        Err(Error::Yaml(_))
    ));
    assert_eq!(
        json_to_yaml(r#"{"service":"api","port":8080}"#).unwrap(),
        "service: api\nport: 8080\n"
    );
    assert!(matches!(json_to_yaml("{bad"), Err(Error::Json(_))));
}

#[test]
fn cli_stdin_to_stdout_compact_and_indented() {
    let input = "name: y2j\nitems:\n  - 1\n  - 2\n";

    let mut child = Command::new(bin_path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "{\"name\":\"y2j\",\"items\":[1,2]}\n"
    );

    // 2-space indent via -i, --indent, --ident
    for args in [
        vec!["-i", "2"],
        vec!["--indent", "2"],
        vec!["--ident", "2"],
        vec!["--indent=2"],
    ] {
        let mut child = Command::new(bin_path())
            .args(&args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(
            out.status.success(),
            "args {args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            "{\n  \"name\": \"y2j\",\n  \"items\": [\n    1,\n    2\n  ]\n}\n"
        );
    }

    // 4-space indent
    let mut child = Command::new(bin_path())
        .args(["-i", "4"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"a:\n  b: 1\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "{\n    \"a\": {\n        \"b\": 1\n    }\n}\n"
    );
}

#[test]
fn cli_file_arguments_and_dash_streams() {
    let dir = TempDir::new("cli");
    let input_path = dir.path().join("in.yaml");
    let output_path = dir.path().join("out.json");
    let stdin_output_path = dir.path().join("stdin-out.json");

    fs::write(&input_path, "a: 1\nb: two\n").unwrap();

    // 1 arg: file -> stdout
    let out = Command::new(bin_path()).arg(&input_path).output().unwrap();
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "{\"a\":1,\"b\":\"two\"}\n"
    );

    // 2 args + --indent 4: file -> file
    let out = Command::new(bin_path())
        .arg(&input_path)
        .arg(&output_path)
        .args(["--indent", "4"])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(out.stdout, b"");
    assert_eq!(
        fs::read_to_string(&output_path).unwrap(),
        "{\n    \"a\": 1,\n    \"b\": \"two\"\n}\n"
    );

    // In-place overwrite reads input before truncating output
    let out = Command::new(bin_path())
        .arg(&input_path)
        .arg(&input_path)
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(
        fs::read_to_string(&input_path).unwrap(),
        "{\"a\":1,\"b\":\"two\"}\n"
    );

    // Explicit '-' for stdin -> file
    let mut child = Command::new(bin_path())
        .arg("-")
        .arg(&stdin_output_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"from_stdin: true\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    assert_eq!(
        fs::read_to_string(&stdin_output_path).unwrap(),
        "{\"from_stdin\":true}\n"
    );
}

#[test]
fn cli_help_version_and_error_exit_codes() {
    let help = Command::new(bin_path()).arg("--help").output().unwrap();
    assert!(help.status.success());
    assert!(String::from_utf8(help.stdout).unwrap().contains("--indent"));

    let version = Command::new(bin_path()).arg("--version").output().unwrap();
    assert!(version.status.success());
    assert!(
        String::from_utf8(version.stdout)
            .unwrap()
            .contains(env!("CARGO_PKG_VERSION"))
    );

    for bad_args in [
        vec!["--bogus"],
        vec!["-i"],
        vec!["--indent", "abc"],
        vec!["-i", "65"],
        vec!["-r", "-i", "2"],
        vec!["a.yaml", "b.json", "c.json"],
        vec!["/nonexistent/does-not-exist.yaml"],
    ] {
        let out = Command::new(bin_path()).args(&bad_args).output().unwrap();
        assert!(
            !out.status.success(),
            "expected failure for args {bad_args:?}"
        );
    }
}

#[test]
fn cli_reverse_json_to_yaml_streams_and_files() {
    let input = r#"{"name":"y2j","items":[1,2]}"#;

    // stdin -> stdout via -r and --reverse
    for flag in ["-r", "--reverse"] {
        let mut child = Command::new(bin_path())
            .arg(flag)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(
            out.status.success(),
            "flag {flag} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            "name: y2j\nitems:\n- 1\n- 2\n"
        );
    }

    // file -> file
    let dir = TempDir::new("reverse");
    let input_path = dir.path().join("in.json");
    let output_path = dir.path().join("out.yaml");
    fs::write(&input_path, r#"{"a":1,"b":true}"#).unwrap();

    let out = Command::new(bin_path())
        .args(["--reverse"])
        .arg(&input_path)
        .arg(&output_path)
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(out.stdout, b"");
    assert_eq!(fs::read_to_string(&output_path).unwrap(), "a: 1\nb: true\n");
}
