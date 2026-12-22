//! Тесты к задачам урока 1.5.

use super::*;

#[test]
fn ticket_price_for_young_children() {
    assert_eq!(ticket_price(0), 0);
    assert_eq!(ticket_price(6), 0);
}

#[test]
fn ticket_price_for_schoolchildren() {
    assert_eq!(ticket_price(7), 100);
    assert_eq!(ticket_price(17), 100);
}

#[test]
fn ticket_price_for_adults() {
    assert_eq!(ticket_price(18), 300);
    assert_eq!(ticket_price(65), 300);
}

#[test]
fn sign_works_for_positive_and_negative() {
    assert_eq!(sign(5), 1);
    assert_eq!(sign(-5), -1);
    assert_eq!(sign(0), 0);
}

#[test]
fn sum_adds_all_elements() {
    assert_eq!(sum(&[1, 2, 3]), 6);
    assert_eq!(sum(&[]), 0);
    assert_eq!(sum(&[-4, 4]), 0);
}

#[test]
fn count_even_counts_even_numbers() {
    assert_eq!(count_even(&[2, 3, 4, 5, 6]), 3);
    assert_eq!(count_even(&[]), 0);
    assert_eq!(count_even(&[1, 3, 5]), 0);
}

#[test]
fn sum_to_adds_range() {
    assert_eq!(sum_to(4), 10);
    assert_eq!(sum_to(0), 0);
    assert_eq!(sum_to(1), 1);
}

#[test]
fn first_over_finds_first_element_above_limit() {
    assert_eq!(first_over(&[3, 9, 12], 5), 9);
    assert_eq!(first_over(&[1, 2], 5), 0);
    assert_eq!(first_over(&[], 5), 0);
}
