//! Тесты к задачам урока 1.6.

use super::*;

#[test]
fn parse_number_parses_integer() {
    assert_eq!(parse_number("42"), 42);
    assert_eq!(parse_number("  7\n"), 7);
    assert_eq!(parse_number("-3"), -3);
}

#[test]
fn double_from_text_doubles_the_number() {
    assert_eq!(double_from_text("21"), 42);
    assert_eq!(double_from_text(" 3 \n"), 6);
}

#[test]
fn trimmed_removes_surrounding_spaces() {
    assert_eq!(trimmed("  привет  "), "привет");
    assert_eq!(trimmed("Мария\n"), "Мария");
}

#[test]
fn sum_from_text_adds_two_numbers() {
    assert_eq!(sum_from_text("2", "3"), 5);
    assert_eq!(sum_from_text("-1", "1"), 0);
}

#[test]
fn celsius_from_text_converts_to_fahrenheit() {
    assert_eq!(celsius_from_text("25"), 77.0);
    assert_eq!(celsius_from_text("0"), 32.0);
}
