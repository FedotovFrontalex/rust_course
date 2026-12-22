//! Тесты к задачам урока 2.3.

use super::*;

#[test]
fn text_length_counts_bytes() {
    assert_eq!(text_length(&String::from("кот")), 6);
    assert_eq!(text_length(&String::new()), 0);
}

#[test]
fn append_suffix_adds_ellipsis() {
    let mut text = String::from("Стоп");
    append_suffix(&mut text);
    assert_eq!(text, "Стоп…");
}

#[test]
fn total_length_sums_two_strings() {
    let a = String::from("аб");
    let b = String::from("abc");
    assert_eq!(total_length(&a, &b), 7);
}

#[test]
fn shift_left_rotates_array() {
    let mut values = [1, 2, 3, 4];
    shift_left(&mut values);
    assert_eq!(values, [2, 3, 4, 1]);
    shift_left(&mut values);
    assert_eq!(values, [3, 4, 1, 2]);
}

#[test]
fn repeat_text_repeats_without_changes() {
    let text = String::from("аб");
    assert_eq!(repeat_text(&text, 3), "абабаб");
    assert_eq!(repeat_text(&text, 1), "аб");
    assert_eq!(text, "аб");
}
