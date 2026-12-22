//! Тесты к задачам урока 6.2.

use super::*;

fn square(value: i32) -> i32 {
    value * value
}

#[test]
fn transform_applies_closure_to_each_element() {
    assert_eq!(transform(&[1, 2, 3], |value| value * 10), vec![10, 20, 30]);
}

#[test]
fn transform_accepts_plain_function() {
    assert_eq!(transform(&[2, 5], square), vec![4, 25]);
}

#[test]
fn transform_handles_empty_slice() {
    assert_eq!(transform(&[], square), Vec::<i32>::new());
}

#[test]
fn run_n_passes_call_numbers() {
    let mut sum = 0;
    run_n(4, |index| sum += index);
    assert_eq!(sum, 6);
}

#[test]
fn run_n_handles_zero_calls() {
    let mut calls = 0;
    run_n(0, |_| calls += 1);
    assert_eq!(calls, 0);
}

#[test]
fn make_adder_adds_base_repeatedly() {
    let add_five = make_adder(5);
    assert_eq!(add_five(3), 8);
    assert_eq!(add_five(-5), 0);
}

#[test]
fn make_counter_counts_from_start() {
    let mut counter = make_counter(10);
    assert_eq!(counter(), 10);
    assert_eq!(counter(), 11);
    assert_eq!(counter(), 12);
}

#[test]
fn make_counter_is_independent_per_factory_call() {
    let mut first = make_counter(10);
    let mut second = make_counter(10);
    assert_eq!(first(), 10);
    assert_eq!(first(), 11);
    assert_eq!(second(), 10);
}

#[test]
fn split_by_divides_items() {
    let (even, odd) = split_by(&[1, 2, 3, 4], |value| value % 2 == 0);
    assert_eq!(even, vec![2, 4]);
    assert_eq!(odd, vec![1, 3]);
}

#[test]
fn split_by_handles_all_matching() {
    let (short, rest) = split_by(&["кот", "пёс"], |word| word.chars().count() == 3);
    assert_eq!(short, vec!["кот", "пёс"]);
    assert_eq!(rest, Vec::<&str>::new());
}
