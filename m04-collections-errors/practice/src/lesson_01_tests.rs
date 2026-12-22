//! Тесты к задачам урока 4.1.

use super::*;

#[test]
fn build_vector_copies_slice_into_vector() {
    assert_eq!(build_vector(&[3, 1, 2]), [3, 1, 2]);
    assert_eq!(build_vector(&[]).len(), 0);
}

#[test]
fn evens_keeps_even_numbers_in_order() {
    assert_eq!(evens(&[1, 2, 3, 4, 6, 7]), [2, 4, 6]);
    assert!(evens(&[1, 3, 5]).is_empty());
    assert!(evens(&[]).is_empty());
}

#[test]
fn double_all_multiplies_every_element() {
    let mut values = vec![1, 2, 3];
    double_all(&mut values);
    assert_eq!(values, [2, 4, 6]);
    let mut single = vec![-3];
    double_all(&mut single);
    assert_eq!(single, [-6]);
}

#[test]
fn last_returns_copy_of_last_element() {
    let values = vec![4, 8, 15];
    assert_eq!(last(&values), Some(15));
    assert_eq!(last(&vec![7]), Some(7));
    assert_eq!(last(&vec![]), None);
}

#[test]
fn rotate_left_moves_first_element_to_end() {
    let mut values = vec![1, 2, 3, 4];
    rotate_left(&mut values);
    assert_eq!(values, [2, 3, 4, 1]);
    let mut single = vec![9];
    rotate_left(&mut single);
    assert_eq!(single, [9]);
    let mut empty: Vec<i32> = Vec::new();
    rotate_left(&mut empty);
    assert!(empty.is_empty());
}
