//! Тесты к задачам урока 13.4: алиасинг.

use super::*;

#[test]
fn checksum_folds_bytes_with_xor() {
    assert_eq!(checksum(&[1, 2, 3]), 0);
    assert_eq!(checksum(&[0xFF]), 255);
    assert_eq!(checksum(&[]), 0);
}

#[test]
fn checksum_returns_a_single_byte_unchanged() {
    assert_eq!(checksum(&[7]), 7);
}

#[test]
fn halves_returns_disjoint_mutable_parts() {
    let mut values = [1, 2, 3, 4];
    let (left, right) = halves(&mut values, 1);

    assert_eq!((left.len(), right.len()), (1, 3));

    left[0] = 10;
    right[2] = 40;

    drop((left, right));

    assert_eq!(values, [10, 2, 3, 40]);
}

#[test]
fn halves_accepts_the_whole_slice_as_one_part() {
    let mut values = [1, 2, 3];
    let (left, right) = halves(&mut values, 3);

    assert_eq!(left, &mut [1, 2, 3][..]);
    assert!(right.is_empty());
}

#[test]
fn shared_counter_starts_at_zero() {
    let counter = SharedCounter::zero();

    assert_eq!(counter.get(), 0);
}

#[test]
fn shared_counter_increments_through_a_shared_reference() {
    let counter = SharedCounter::zero();

    counter.increment();
    counter.increment();
    counter.increment();

    assert_eq!(counter.get(), 3);
}

#[test]
fn fill_with_indexes_writes_indexes() {
    let mut values = [0; 4];

    fill_with_indexes(&mut values);

    assert_eq!(values, [0, 1, 2, 3]);
}

#[test]
fn fill_with_indexes_handles_an_empty_slice() {
    let mut values: Vec<u32> = Vec::new();

    fill_with_indexes(&mut values);

    assert!(values.is_empty());
}

#[test]
fn swap_halves_exchanges_both_halves() {
    let mut values = [1, 2, 3, 4];

    swap_halves(&mut values);

    assert_eq!(values, [3, 4, 1, 2]);
}

#[test]
fn swap_halves_leaves_an_odd_slice_alone() {
    let mut values = [1, 2, 3];

    swap_halves(&mut values);

    assert_eq!(values, [1, 2, 3]);
}

#[test]
fn swap_halves_handles_an_empty_slice() {
    let mut values: Vec<i32> = Vec::new();

    swap_halves(&mut values);

    assert!(values.is_empty());
}
