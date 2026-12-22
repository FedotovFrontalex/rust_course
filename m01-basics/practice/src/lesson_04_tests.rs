//! Тесты к задачам урока 1.4.

use super::*;

#[test]
fn double_doubles_the_number() {
    assert_eq!(double(21), 42);
    assert_eq!(double(0), 0);
    assert_eq!(double(-5), -10);
}

#[test]
fn rectangle_area_multiplies_sides() {
    assert_eq!(rectangle_area(3, 4), 12);
    assert_eq!(rectangle_area(0, 5), 0);
}

#[test]
fn sum_first_two_adds_two_elements() {
    assert_eq!(sum_first_two(&[10, 20, 30]), 30);
    assert_eq!(sum_first_two(&[1, 2]), 3);
}

#[test]
fn split_minutes_splits_hours_and_minutes() {
    assert_eq!(split_minutes(135), (2, 15));
    assert_eq!(split_minutes(45), (0, 45));
    assert_eq!(split_minutes(120), (2, 0));
}

#[test]
fn fix_half_returns_half() {
    assert_eq!(fix_half(9.0), 4.5);
    assert_eq!(fix_half(3.0), 1.5);
}
