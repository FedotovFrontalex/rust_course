//! Тесты к задачам урока 1.1.

use super::*;

#[test]
fn make_ten_returns_ten() {
    assert_eq!(make_ten(), 10);
}

#[test]
fn with_shadowing_returns_twelve() {
    assert_eq!(with_shadowing(), 12);
}

#[test]
fn minutes_in_converts_hours() {
    assert_eq!(minutes_in(3), 180);
    assert_eq!(minutes_in(1), 60);
}

#[test]
fn minutes_in_handles_zero_hours() {
    assert_eq!(minutes_in(0), 0);
}

#[test]
fn swap_exchanges_values() {
    assert_eq!(swap(), 21);
}
