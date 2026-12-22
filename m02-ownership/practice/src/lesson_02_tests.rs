//! Тесты к задачам урока 2.2.

use super::*;

#[test]
fn add_exclamation_appends_sign() {
    assert_eq!(add_exclamation(String::from("Стоп")), "Стоп!");
    assert_eq!(add_exclamation(String::from("Привет")), "Привет!");
}

#[test]
fn moved_owner_returns_value_back() {
    assert_eq!(moved_owner(), "*Владелец*");
}

#[test]
fn keep_lengths_sums_lengths() {
    assert_eq!(keep_lengths(String::from("аб"), String::from("abc")), 7);
    assert_eq!(keep_lengths(String::new(), String::new()), 0);
}

#[test]
fn shout_clone_keeps_original() {
    assert_eq!(
        shout_clone(String::from("Привет")),
        (String::from("Привет"), String::from("Привет!"))
    );
}

#[test]
fn first_and_copy_copies_array() {
    assert_eq!(first_and_copy([5, 6, 7, 8]), ([0, 6, 7, 8], 5));
}
