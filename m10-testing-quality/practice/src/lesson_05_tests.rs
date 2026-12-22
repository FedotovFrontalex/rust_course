//! Тесты к задачам урока 10.5: каждая быстрая версия сверяется
//! с медленным эталоном на известных и случайных входах.

use super::*;
use proptest::prelude::*;

#[test]
fn sum_squares_examples() {
    assert_eq!(sum_squares(0), 0);
    assert_eq!(sum_squares(1), 1);
    assert_eq!(sum_squares(100), 338350);
    assert_eq!(sum_squares(5000), sum_squares_loop(5000));
}

#[test]
fn word_frequencies_examples() {
    let frequencies = word_frequencies("кот пёс кот");
    assert_eq!(frequencies.get("кот"), Some(&2));
    assert_eq!(frequencies.get("пёс"), Some(&1));
    assert!(word_frequencies("  ").is_empty());
}

#[test]
fn indent_examples() {
    let lines = [String::from("первая"), String::from("вторая")];
    assert_eq!(indent(&lines, 2), "  первая\n  вторая");
    assert_eq!(indent(&lines, 0), "первая\nвторая");
    assert_eq!(indent(&[], 4), "");
}

#[test]
fn fibonacci_examples() {
    assert_eq!(fibonacci(0), 1);
    assert_eq!(fibonacci(1), 1);
    assert_eq!(fibonacci(10), 89);
    assert_eq!(fibonacci(90), 4660046610375530309);
}

#[test]
fn starred_count_substrings_examples() {
    assert_eq!(count_substrings("абракадабра", "а"), 5);
    assert_eq!(count_substrings("aaa", "aa"), 1);
    assert_eq!(count_substrings("абрабра", "бра"), 2);
    assert_eq!(count_substrings("ааа", ""), 0);
    assert_eq!(count_substrings("", "а"), 0);
}

proptest! {
    #[test]
    fn sum_squares_matches_the_loop(n in 0u64..5000) {
        prop_assert_eq!(sum_squares(n), sum_squares_loop(n));
    }

    #[test]
    fn word_frequencies_match_the_naive_version(text in "[a-z ]{0,60}") {
        prop_assert_eq!(word_frequencies(&text), word_frequencies_naive(&text));
    }

    #[test]
    fn fibonacci_matches_the_recursion(n in 0u64..15) {
        prop_assert_eq!(fibonacci(n), fibonacci_recursive(n));
    }

    #[test]
    fn count_substrings_match_the_naive_version(haystack in "[ab]{0,40}", needle in "[ab]{1,3}") {
        prop_assert_eq!(
            count_substrings(&haystack, &needle),
            count_substrings_naive(&haystack, &needle)
        );
    }
}
