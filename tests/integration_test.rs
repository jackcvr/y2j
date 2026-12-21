//! Integration tests for `rust-project-template`.

use rust_project_template::{Error, greet};

#[test]
fn greets_provided_name() {
    assert_eq!(greet("Template"), Ok(String::from("Hello, Template!")));
}

#[test]
fn rejects_empty_name() {
    assert_eq!(greet("   "), Err(Error::EmptyInput));
    assert_eq!(Error::EmptyInput.to_string(), "input must not be empty");
}
