//! Core library for `rust-project-template`.
//!
//! Keep domain logic in library modules so it can be reused and tested independently
//! from the binary entrypoint in `src/main.rs`.

pub mod error;

pub use error::{Error, Result};

/// Formats a greeting for the given name.
///
/// Leading and trailing whitespace is trimmed from `name`.
///
/// # Errors
///
/// Returns [`Error::EmptyInput`] if `name` is empty or contains only whitespace.
///
/// # Examples
///
/// ```
/// use rust_project_template::greet;
///
/// assert_eq!(greet("Rust"), Ok(String::from("Hello, Rust!")));
/// ```
pub fn greet(name: &str) -> Result<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(Error::EmptyInput);
    }

    Ok(format!("Hello, {trimmed}!"))
}

#[cfg(test)]
mod tests {
    use super::{Error, greet};

    #[test]
    fn greet_formats_valid_name() {
        assert_eq!(greet("world"), Ok(String::from("Hello, world!")));
    }

    #[test]
    fn greet_trims_surrounding_whitespace() {
        assert_eq!(greet("  Rust  "), Ok(String::from("Hello, Rust!")));
    }

    #[test]
    fn greet_rejects_blank_input() {
        assert_eq!(greet("   "), Err(Error::EmptyInput));
        assert_eq!(greet(""), Err(Error::EmptyInput));
    }
}
