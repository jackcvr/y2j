//! YAML to JSON (and JSON to YAML) converter library (`y2j`).

pub mod cli;
pub mod error;

use std::io;

use serde::{Deserialize as _, Serialize as _};
use serde_json::ser::PrettyFormatter;

pub use error::{Error, Result};

/// Maximum supported number of spaces per JSON indentation level.
pub const MAX_INDENT: usize = 64;

/// Converts a YAML string into a JSON string.
///
/// - Empty or comment-only YAML produces `"null"`.
/// - Single-document YAML produces the corresponding JSON value.
/// - Multi-document YAML streams (`---`) produce a JSON array of documents.
/// - YAML merge keys (`<<`) are expanded and mapping key order is preserved.
/// - Pass `Some(n)` for `indent` (up to [`MAX_INDENT`]) to pretty-print using `n` spaces per
///   indentation level, or `None` for compact single-line JSON.
///
/// # Errors
///
/// Returns [`Error::InvalidIndent`] if `indent` exceeds [`MAX_INDENT`], [`Error::Yaml`] if
/// parsing or merge expansion fails, or [`Error::Json`] if a YAML value (such as a non-scalar
/// mapping key) cannot be serialized as JSON.
///
/// # Examples
///
/// ```
/// use y2j::yaml_to_json;
///
/// assert_eq!(yaml_to_json("a: 1\nb: true\n", None)?, r#"{"a":1,"b":true}"#);
/// assert_eq!(yaml_to_json("a: 1\n", Some(2))?, "{\n  \"a\": 1\n}");
/// assert_eq!(yaml_to_json("a: 1\n", Some(4))?, "{\n    \"a\": 1\n}");
/// # Ok::<(), y2j::Error>(())
/// ```
pub fn yaml_to_json(yaml: &str, indent: Option<usize>) -> Result<String> {
    if let Some(spaces) = indent
        && spaces > MAX_INDENT
    {
        return Err(Error::InvalidIndent {
            indent: spaces,
            max: MAX_INDENT,
        });
    }

    let mut docs = Vec::new();
    for document in yaml_serde::Deserializer::from_str(yaml) {
        let mut value = yaml_serde::Value::deserialize(document)?;
        value.apply_merge()?;
        docs.push(value);
    }

    let value = match docs.len() {
        0 => yaml_serde::Value::Null,
        1 => docs.pop().unwrap_or(yaml_serde::Value::Null),
        _ => yaml_serde::Value::Sequence(docs),
    };

    if let Some(spaces) = indent {
        let indent_bytes = vec![b' '; spaces];
        let mut buf = Vec::new();
        let formatter = PrettyFormatter::with_indent(&indent_bytes);
        let mut serializer = serde_json::Serializer::with_formatter(&mut buf, formatter);
        value.serialize(&mut serializer)?;
        String::from_utf8(buf)
            .map_err(|err| Error::Io(io::Error::new(io::ErrorKind::InvalidData, err)))
    } else {
        Ok(serde_json::to_string(&value)?)
    }
}

/// Converts a JSON string into a YAML string, preserving object key order.
///
/// # Errors
///
/// Returns [`Error::Json`] if `json` is not valid JSON, or [`Error::Yaml`] if YAML
/// serialization fails.
///
/// # Examples
///
/// ```
/// use y2j::json_to_yaml;
///
/// assert_eq!(json_to_yaml(r#"{"a":1,"b":true}"#)?, "a: 1\nb: true\n");
/// # Ok::<(), y2j::Error>(())
/// ```
pub fn json_to_yaml(json: &str) -> Result<String> {
    let value: yaml_serde::Value = serde_json::from_str(json)?;
    Ok(yaml_serde::to_string(&value)?)
}

#[cfg(test)]
mod tests {
    use super::{Error, json_to_yaml, yaml_to_json};

    #[test]
    fn converts_empty_and_comments_to_null() {
        assert_eq!(yaml_to_json("", None).unwrap(), "null");
        assert_eq!(yaml_to_json("  \n# comment\n", None).unwrap(), "null");
    }

    #[test]
    fn preserves_key_order_and_applies_custom_indent() {
        let yaml = "z: 1\na: 2\nm:\n  - true\n  - null\n  - hello\n";
        assert_eq!(
            yaml_to_json(yaml, None).unwrap(),
            r#"{"z":1,"a":2,"m":[true,null,"hello"]}"#
        );
        assert_eq!(
            yaml_to_json(yaml, Some(2)).unwrap(),
            "{\n  \"z\": 1,\n  \"a\": 2,\n  \"m\": [\n    true,\n    null,\n    \"hello\"\n  ]\n}"
        );
        assert_eq!(
            yaml_to_json("a:\n  b: 1\n", Some(4)).unwrap(),
            "{\n    \"a\": {\n        \"b\": 1\n    }\n}"
        );
        assert_eq!(yaml_to_json("a: 1\n", Some(0)).unwrap(), "{\n\"a\": 1\n}");
    }

    #[test]
    fn handles_anchors_aliases_and_merge_keys() {
        let yaml = "\
defaults: &defaults
  adapter: postgres
  host: localhost

development:
  <<: *defaults
  database: dev_db
";
        let json = yaml_to_json(yaml, None).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["development"]["adapter"], "postgres");
        assert_eq!(parsed["development"]["host"], "localhost");
        assert_eq!(parsed["development"]["database"], "dev_db");
    }

    #[test]
    fn converts_multi_document_yaml_to_json_array() {
        let yaml = "---\na: 1\n---\nb: 2\n";
        assert_eq!(yaml_to_json(yaml, None).unwrap(), r#"[{"a":1},{"b":2}]"#);
    }

    #[test]
    fn rejects_invalid_yaml_and_complex_keys() {
        assert!(matches!(
            yaml_to_json("a: [1, 2\n", None),
            Err(Error::Yaml(_))
        ));
        assert!(matches!(
            yaml_to_json("? [1, 2]\n: value\n", None),
            Err(Error::Json(_))
        ));
    }

    #[test]
    fn converts_json_to_yaml_preserving_key_order() {
        let json = r#"{"z":1,"a":[true,null,"hi"]}"#;
        let yaml = json_to_yaml(json).unwrap();
        assert_eq!(yaml, "z: 1\na:\n- true\n- null\n- hi\n");
        assert_eq!(yaml_to_json(&yaml, None).unwrap(), json);
    }

    #[test]
    fn rejects_excessive_indent() {
        assert!(matches!(
            yaml_to_json("a: 1\n", Some(super::MAX_INDENT + 1)),
            Err(Error::InvalidIndent {
                indent,
                max: super::MAX_INDENT
            }) if indent == super::MAX_INDENT + 1
        ));
        assert!(matches!(
            yaml_to_json("a: 1\n", Some(usize::MAX)),
            Err(Error::InvalidIndent {
                indent: usize::MAX,
                max: super::MAX_INDENT
            })
        ));
        assert!(yaml_to_json("a: 1\n", Some(super::MAX_INDENT)).is_ok());
    }

    #[test]
    fn rejects_invalid_json() {
        assert!(matches!(json_to_yaml("{bad"), Err(Error::Json(_))));
        assert!(matches!(json_to_yaml(""), Err(Error::Json(_))));
    }
}
