//! Тесты к задачам урока 0.3. Первый проект.

use super::*;

#[test]
fn hello_returns_text_of_a_new_project() {
    assert_eq!(hello(), "Hello, world!");
}

#[test]
fn printed_line_follows_the_order_of_arguments() {
    assert_eq!(printed_line(), "Rust: версия 1.0 вышла в 2015 году");
}

#[test]
fn swapped_line_follows_the_new_order() {
    assert_eq!(printed_line_swapped(), "В 2015 году вышла версия 1.0");
}
