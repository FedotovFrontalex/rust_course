//! Тесты к задачам урока 4.4.

use super::*;

#[test]
fn must_positive_returns_number() {
    assert_eq!(must_positive(7), 7);
}

#[test]
#[should_panic(expected = "ожидалось положительное число, получено 0")]
fn must_positive_rejects_zero() {
    must_positive(0);
}

#[test]
fn must_have_returns_value() {
    assert_eq!(must_have(Some(5)), 5);
}

#[test]
#[should_panic(expected = "значение отсутствует")]
fn must_have_rejects_none() {
    must_have(None);
}

#[test]
fn element_at_returns_element() {
    assert_eq!(element_at(&[10, 20, 30], 1), 20);
}

#[test]
#[should_panic(expected = "нет элемента с индексом 5")]
fn element_at_rejects_bad_index() {
    element_at(&[10, 20, 30], 5);
}

#[test]
fn half_even_halves_number() {
    assert_eq!(half_even(8), 4);
}

#[test]
#[should_panic(expected = "число 7 нечётное")]
fn half_even_rejects_odd_number() {
    half_even(7);
}

#[test]
fn must_parse_returns_number() {
    assert_eq!(must_parse("42"), 42);
}

#[test]
#[should_panic(expected = "не число: «кот»")]
fn must_parse_rejects_text() {
    must_parse("кот");
}
