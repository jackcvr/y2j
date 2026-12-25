//! Error types for `y2j`.

use std::fmt;
use std::io;

/// Convenience [`Result`](std::result::Result) alias using this crate's [`Error`] type.
pub type Result<T> = std::result::Result<T, Error>;

/// Errors returned by `y2j` operations.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// Failed to parse YAML input or apply YAML merge keys.
    Yaml(yaml_serde::Error),
    /// Failed to serialize JSON output.
    Json(serde_json::Error),
    /// Failed to read input or write output.
    Io(io::Error),
    /// Command-line argument parsing failed.
    Cli(String),
    /// Requested indentation width exceeded [`crate::MAX_INDENT`].
    InvalidIndent {
        /// Requested number of spaces per indentation level.
        indent: usize,
        /// Maximum supported indentation width.
        max: usize,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Yaml(err) => write!(f, "YAML error: {err}"),
            Self::Json(err) => write!(f, "JSON error: {err}"),
            Self::Io(err) => write!(f, "I/O error: {err}"),
            Self::Cli(msg) => write!(f, "invalid arguments: {msg}"),
            Self::InvalidIndent { indent, max } => {
                write!(f, "indent width {indent} exceeds maximum allowed ({max})")
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Yaml(err) => Some(err),
            Self::Json(err) => Some(err),
            Self::Io(err) => Some(err),
            Self::Cli(_) | Self::InvalidIndent { .. } => None,
        }
    }
}

impl From<yaml_serde::Error> for Error {
    fn from(err: yaml_serde::Error) -> Self {
        Self::Yaml(err)
    }
}

impl From<serde_json::Error> for Error {
    fn from(err: serde_json::Error) -> Self {
        Self::Json(err)
    }
}

impl From<io::Error> for Error {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}
