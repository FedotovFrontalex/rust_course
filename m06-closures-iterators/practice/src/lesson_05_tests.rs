//! Тесты к задачам урока 6.5.

use super::*;

#[test]
fn squares_collects_results() {
    assert_eq!(squares(&[1, 2, 3]), vec![1, 4, 9]);
    assert_eq!(squares(&[-2]), vec![4]);
    assert_eq!(squares(&[]), Vec::<i32>::new());
}

#[test]
fn average_divides_sum_by_count() {
    let result = average(&[1.0, 2.0, 3.0, 4.0]).expect("ожидали Some");
    assert!((result - 2.5).abs() < 0.001);
}

#[test]
fn average_returns_none_for_empty_slice() {
    assert_eq!(average(&[]), None);
}

#[test]
fn join_glues_words_with_separator() {
    assert_eq!(join(&["кот", "пёс"], ", "), "кот, пёс");
    assert_eq!(join(&["кот"], ", "), "кот");
    assert_eq!(join(&[], ", "), "");
}

#[test]
fn split_signs_divides_by_sign() {
    let (positive, rest) = split_signs(&[1, -2, 3, 0]);
    assert_eq!(positive, vec![1, 3]);
    assert_eq!(rest, vec![-2, 0]);
}

#[test]
fn split_signs_handles_empty_slice() {
    assert_eq!(split_signs(&[]), (Vec::<i32>::new(), Vec::<i32>::new()));
}

#[test]
fn running_sums_accumulates() {
    assert_eq!(running_sums(&[1, 2, 3, 4]), vec![1, 3, 6, 10]);
    assert_eq!(running_sums(&[-1, -1]), vec![-1, -2]);
    assert_eq!(running_sums(&[]), Vec::<i32>::new());
}
