//! Тесты к задачам урока 2.4.

use super::*;

#[test]
fn count_positive_counts_values_above_zero() {
    assert_eq!(count_positive(&[-1, 2, 0, 5]), 2);
    assert_eq!(count_positive(&[]), 0);
    assert_eq!(count_positive(&[7, 8]), 2);
}

#[test]
fn tail_skips_first_element() {
    let values = [1, 2, 3];
    let rest = tail(&values);
    assert_eq!(rest.len(), 2);
    assert_eq!(rest[0], 2);
    assert_eq!(rest[1], 3);
}

#[test]
fn tail_of_short_slice_is_empty() {
    let single = [5];
    assert_eq!(tail(&single).len(), 0);
    let empty: [i32; 0] = [];
    assert_eq!(tail(&empty).len(), 0);
}

#[test]
fn starts_with_hello_checks_first_five_bytes() {
    assert!(starts_with_hello("hello world"));
    assert!(starts_with_hello("hello"));
    assert!(!starts_with_hello("привет"));
    assert!(!starts_with_hello("hell"));
}

#[test]
fn middle_part_cuts_by_byte_range() {
    let text = String::from("Привет, мир");
    assert_eq!(middle_part(&text, 14, 20), "мир");
    assert_eq!(middle_part(&text, 0, 12), "Привет");
}

#[test]
fn longest_word_finds_word_with_most_characters() {
    assert_eq!(longest_word("кот пёс бегемот"), "бегемот");
    assert_eq!(longest_word("язык Rust"), "язык");
    assert_eq!(longest_word(""), "");
    assert_eq!(longest_word("  много   пробелов  "), "пробелов");
}
