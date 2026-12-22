//! Тесты к задачам урока 13.2: сырые указатели.

use std::ptr;

use super::*;

#[test]
fn sum_raw_adds_every_element() {
    assert_eq!(sum_raw(&[1, 2, 3, 4]), 10);
}

#[test]
fn sum_raw_handles_an_empty_slice() {
    assert_eq!(sum_raw(&[]), 0);
}

#[test]
fn at_raw_reads_inside_the_slice() {
    assert_eq!(at_raw(&[10, 20, 30], 1), Some(20));
}

#[test]
fn at_raw_rejects_an_index_outside() {
    assert_eq!(at_raw(&[10, 20, 30], 3), None);
}

#[test]
fn swap_ends_exchanges_the_edges() {
    let mut values = [1, 2, 3, 4];

    swap_ends(&mut values);

    assert_eq!(values, [4, 2, 3, 1]);
}

#[test]
fn swap_ends_leaves_short_slices_alone() {
    let mut single = [7];
    let mut empty: [i32; 0] = [];

    swap_ends(&mut single);
    swap_ends(&mut empty);

    assert_eq!(single, [7]);
    assert_eq!(empty, []);
}

#[test]
fn non_null_count_skips_null_pointers() {
    let value = 5;
    let pointers = [&value as *const i32, ptr::null(), &value as *const i32];

    assert_eq!(non_null_count(&pointers), 2);
}

#[test]
fn non_null_count_handles_only_null_and_empty() {
    let pointers = [ptr::null::<i32>(), ptr::null()];

    assert_eq!(non_null_count(&pointers), 0);
    assert_eq!(non_null_count(&[]), 0);
}

#[test]
fn copy_prefix_copies_the_whole_source_into_a_longer_target() {
    let mut target = [0; 5];

    let copied = copy_prefix(&[1, 2, 3], &mut target);

    assert_eq!(copied, 3);
    assert_eq!(target, [1, 2, 3, 0, 0]);
}

#[test]
fn copy_prefix_stops_at_the_end_of_the_target() {
    let mut target = [0; 2];

    let copied = copy_prefix(&[1, 2, 3], &mut target);

    assert_eq!(copied, 2);
    assert_eq!(target, [1, 2]);
}
