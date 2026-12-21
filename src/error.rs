//! Error types for the crate.

use std::fmt;

/// Convenience [`Result`](std::result::Result) alias using this crate's [`Error`] type.
pub type Result<T> = std::result::Result<T, Error>;

/// Errors returned by crate operations.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// Input was empty or contained only whitespace.
    EmptyInput,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyInput => f.write_str("input must not be empty"),
        }
    }
}

impl std::error::Error for Error {}
