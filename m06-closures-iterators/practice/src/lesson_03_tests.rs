//! Тесты к задачам урока 6.3.

use super::*;

#[test]
fn sum_all_adds_values() {
    assert_eq!(sum_all(&[1, 2, 3]), 6);
    assert_eq!(sum_all(&[-5, 5]), 0);
}

#[test]
fn sum_all_handles_empty_slice() {
    assert_eq!(sum_all(&[]), 0);
}

#[test]
fn double_all_doubles_in_place() {
    let mut values = [1, 2, 3];
    double_all(&mut values);
    assert_eq!(values, [2, 4, 6]);
}

#[test]
fn double_all_handles_empty_slice() {
    let mut values: Vec<i32> = Vec::new();
    double_all(&mut values);
    assert_eq!(values, Vec::<i32>::new());
}

#[test]
fn count_words_counts_words() {
    assert_eq!(count_words("кот пёс бык"), 3);
    assert_eq!(count_words("  много   пробелов  "), 2);
}

#[test]
fn count_words_handles_empty_text() {
    assert_eq!(count_words(""), 0);
    assert_eq!(count_words("   "), 0);
}

#[test]
fn longest_line_finds_longest() {
    assert_eq!(
        longest_line("кот\nбегемот\nпёс"),
        Some(String::from("бегемот"))
    );
}

#[test]
fn longest_line_keeps_first_of_equal_length() {
    assert_eq!(longest_line("кот\nпёс"), Some(String::from("кот")));
}

#[test]
fn longest_line_returns_none_for_empty_text() {
    assert_eq!(longest_line(""), None);
}

#[test]
fn count_until_stops_at_value() {
    let items = vec![1, 2, 3, 2, 1];
    assert_eq!(count_until(items.into_iter(), 2), 1);
    assert_eq!(count_until(0..10, 7), 7);
}

#[test]
fn count_until_counts_all_without_stop() {
    let items = vec![1, 2];
    assert_eq!(count_until(items.into_iter(), 9), 2);
    assert_eq!(count_until(Vec::<i32>::new().into_iter(), 0), 0);
}
