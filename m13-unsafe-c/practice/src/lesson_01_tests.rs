//! Тесты к задачам урока 13.1: безопасные обёртки над небезопасными операциями.

use super::*;

#[test]
fn pick_returns_an_element_inside_the_slice() {
    assert_eq!(pick(&[3, 5, 8], 1), Some(5));
}

#[test]
fn pick_rejects_an_index_outside_the_slice() {
    assert_eq!(pick(&[3, 5, 8], 3), None);
}

#[test]
fn pick_handles_an_empty_slice() {
    assert_eq!(pick(&[], 0), None);
}

#[test]
fn root_of_a_perfect_square() {
    assert!((root(81.0) - 9.0).abs() < 1e-9);
}

#[test]
fn root_is_close_to_the_standard_one() {
    assert!((root(2.0) - 2.0_f64.sqrt()).abs() < 1e-12);
}

#[test]
fn root_of_a_negative_is_nan() {
    assert!(root(-1.0).is_nan());
}

#[test]
fn id_bytes_round_trips_little_endian_bytes() {
    assert_eq!(id_bytes(u32::from_le_bytes([4, 3, 2, 1])), [4, 3, 2, 1]);
}

#[test]
fn id_bytes_of_zero_are_zero() {
    assert_eq!(id_bytes(0), [0; 4]);
}

#[test]
fn split_evenly_halves_an_even_slice() {
    assert_eq!(
        split_evenly(&[1, 2, 3, 4]),
        Some((&[1, 2][..], &[3, 4][..]))
    );
}

#[test]
fn split_evenly_accepts_an_empty_slice() {
    assert_eq!(split_evenly(&[]), Some((&[][..], &[][..])));
}

#[test]
fn split_evenly_rejects_an_odd_slice() {
    assert_eq!(split_evenly(&[1, 2, 3]), None);
}
