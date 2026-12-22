//! Готовые тесты к задачам 1–3 урока 3.6.
//!
//! Сначала все три проваливаются: найдите ошибки в функциях.

use super::*;

#[test]
fn is_even_recognizes_even_and_odd() {
    assert!(is_even(4));
    assert!(!is_even(7));
    assert!(!is_even(-3));
}

#[test]
fn average_returns_middle() {
    assert_eq!(average(3, 5), 4);
    assert_eq!(average(10, 20), 15);
    assert_eq!(average(-4, 4), 0);
}

#[test]
fn clamp_keeps_value_in_range() {
    assert_eq!(clamp(5, 0, 10), 5);
    assert_eq!(clamp(-3, 0, 10), 0);
    assert_eq!(clamp(15, 0, 10), 10);
}
