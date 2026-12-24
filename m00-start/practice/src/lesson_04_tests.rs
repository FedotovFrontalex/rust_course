//! Тесты к задачам урока 0.4. Повседневные инструменты.

use super::*;

#[test]
fn first_version_year_returns_2015() {
    assert_eq!(first_version_year(), 2015);
}

#[test]
fn language_returns_rust() {
    assert_eq!(language(), "Rust");
}

#[test]
fn answer_returns_a_number() {
    assert_eq!(answer(), 42);
}
