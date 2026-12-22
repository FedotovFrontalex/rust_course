//! Тесты к задачам урока 1.2.

use super::*;

#[test]
fn minutes_to_hours_counts_full_hours() {
    assert_eq!(minutes_to_hours(135), 2);
    assert_eq!(minutes_to_hours(59), 0);
    assert_eq!(minutes_to_hours(120), 2);
}

#[test]
fn leftover_minutes_returns_remainder() {
    assert_eq!(leftover_minutes(135), 15);
    assert_eq!(leftover_minutes(60), 0);
}

#[test]
fn average_two_returns_three_and_a_half() {
    assert_eq!(average_two(), 3.5);
}

#[test]
fn average_broken_keeps_fraction() {
    assert_eq!(average_broken(), 3.5);
}

#[test]
fn add_calories_does_not_overflow() {
    assert_eq!(add_calories(), 255);
}
