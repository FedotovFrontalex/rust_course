//! Тесты к задачам урока 1.3.

use super::*;

#[test]
fn second_returns_second_element() {
    let days = [31, 28, 31, 30, 31, 30, 31];
    assert_eq!(second(days), 28);
}

#[test]
fn set_third_replaces_third_element() {
    assert_eq!(set_third(), [1, 2, 10]);
}

#[test]
fn middle_counts_five_elements() {
    let week = [31, 28, 31, 30, 31, 30, 31];
    assert_eq!(middle(week), 5);
}

#[test]
fn swap_coordinates_returns_reversed_tuple() {
    assert_eq!(swap_coordinates(), (20, 10));
}

#[test]
fn last_index_is_one_less_than_length() {
    assert_eq!(last_index(4), 3);
    assert_eq!(last_index(1), 0);
}
