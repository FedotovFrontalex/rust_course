//! Тесты к задачам урока 18.4. «Быстрее вычисления».

use super::*;

#[test]
fn sum_even_adds_divisible_by_two() {
    let data = [1, 2, 3, 4];
    assert_eq!(sum_even(&data), 6);
    let odd = [1, 3];
    assert_eq!(sum_even(&odd), 0);
    assert_eq!(sum_even(&[]), 0);
}

#[test]
fn max_difference_spreads_extremes() {
    let data = [3, 7, 1];
    assert_eq!(max_difference(&data), 6);
    let single = [5];
    assert_eq!(max_difference(&single), 0);
    assert_eq!(max_difference(&[]), 0);
}

#[test]
fn first_duplicate_returns_earliest_repeat() {
    let data = [3, 1, 2, 3];
    assert_eq!(first_duplicate(&data), Some(3));
    let unique = [1, 2, 3];
    assert_eq!(first_duplicate(&unique), None);
}

#[test]
fn reverse_digits_mirrors_number() {
    assert_eq!(reverse_digits(123), 321);
    assert_eq!(reverse_digits(100), 1);
    assert_eq!(reverse_digits(0), 0);
}

#[test]
fn loop_and_iter_sums_match() {
    let data: Vec<u64> = (0..1_000_000).collect();
    assert_eq!(sum_with_loop(&data), sum_with_iter(&data));
}
