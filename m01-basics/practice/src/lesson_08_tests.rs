//! Тесты к задачам урока 1.8.

use super::*;

#[test]
fn hours_counts_full_hours() {
    assert_eq!(hours(135), 2);
    assert_eq!(hours(59), 0);
}

#[test]
fn average_returns_mean() {
    assert_eq!(average(3, 4), 3);
    assert_eq!(average(10, 20), 15);
}

#[test]
fn half_divides_by_two() {
    assert_eq!(half(9.0), 4.5);
}
