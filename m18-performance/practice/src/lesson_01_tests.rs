//! Тесты к задачам урока 18.1.

use super::*;

#[test]
fn linear_search_finds_the_first_occurrence() {
    assert_eq!(linear_search(&[10, 20, 30], 20), Some(1));
    assert_eq!(linear_search(&[10, 20, 30], 40), None);
    assert_eq!(linear_search(&[], 1), None);
}

#[test]
fn binary_search_works_on_sorted_data() {
    assert_eq!(binary_search(&[10, 20, 30], 20), Some(1));
    assert_eq!(binary_search(&[10, 20, 30], 40), None);
    assert_eq!(binary_search(&[10, 20, 30], 10), Some(0));
}

#[test]
fn common_prefix_finds_the_longest_match() {
    assert_eq!(common_prefix("программа", "прогресс"), "прогр");
    assert_eq!(common_prefix("abc", "abc"), "abc");
    assert_eq!(common_prefix("ab", "bc"), "");
}

#[test]
fn saturating_sum_does_not_overflow() {
    assert_eq!(saturating_sum(&[1, 2, 3]), 6);
    assert_eq!(saturating_sum(&[u64::MAX, 1]), u64::MAX);
    assert_eq!(saturating_sum(&[]), 0);
}

#[test]
fn binary_makes_fewer_comparisons_than_linear() {
    let data: Vec<u32> = (0..1000).collect();
    let linear = linear_comparisons(&data, 999);
    let binary = binary_comparisons(&data, 999);
    assert_eq!(linear, 1000);
    assert!(binary <= 10, "бинарный: {binary}");
    assert!(binary < linear, "бинарный должен быть быстрее: {binary} < {linear}");
}
