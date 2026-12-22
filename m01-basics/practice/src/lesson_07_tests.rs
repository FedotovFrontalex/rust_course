//! Тесты к задачам урока 1.7.

use super::*;

#[test]
fn greeting_names_the_person() {
    assert_eq!(greeting("Мария"), "Привет, Мария!");
    assert_eq!(greeting("Иван"), "Привет, Иван!");
}

#[test]
fn price_label_prints_two_decimals() {
    assert_eq!(price_label(149.9), "149.90 руб.");
    assert_eq!(price_label(12.5), "12.50 руб.");
}

#[test]
fn padded_aligns_number_to_the_right() {
    assert_eq!(padded(7), "   7");
    assert_eq!(padded(42), "  42");
    assert_eq!(padded(1234), "1234");
}

#[test]
fn binary_prints_binary_digits() {
    assert_eq!(binary(5), "101");
    assert_eq!(binary(0), "0");
    assert_eq!(binary(255), "11111111");
}
