//! Тесты к задачам урока 13.7: безопасные обёртки.

use std::thread;

use super::*;

#[test]
fn non_empty_last_follows_push() {
    let mut scores = NonEmpty::new(5);

    assert_eq!(scores.last(), &5);
    scores.push(7);
    assert_eq!(scores.last(), &7);
}

#[test]
fn non_empty_pop_keeps_the_last_element() {
    let mut scores = NonEmpty::new(5);
    scores.push(7);

    assert_eq!(scores.pop(), Some(7));
    assert_eq!(scores.pop(), None);
    assert_eq!(scores.last(), &5);
}

#[test]
fn span_measures_the_distance() {
    let span = Span::new(3, 7).expect("начало не больше конца");

    assert_eq!(span.length(), 4);
}

#[test]
fn span_accepts_empty_and_full_ranges() {
    assert_eq!(Span::new(5, 5).map(Span::length), Some(0));
    assert_eq!(Span::new(0, u32::MAX).map(Span::length), Some(u32::MAX));
}

#[test]
fn span_rejects_reversed_bounds() {
    assert!(Span::new(7, 3).is_none());
}

#[test]
fn buffer_starts_zeroed() {
    let buffer = Buffer::zeros(4);

    assert_eq!(buffer.as_slice(), &[0u8, 0, 0, 0][..]);
}

#[test]
fn buffer_can_be_filled() {
    let mut buffer = Buffer::zeros(3);

    buffer.fill(9);

    assert_eq!(buffer.as_slice(), &[9u8, 9, 9][..]);
}

#[test]
fn buffer_of_zero_size_is_empty() {
    let mut buffer = Buffer::zeros(0);

    buffer.fill(1);

    assert!(buffer.as_slice().is_empty());
}

#[test]
fn buffer_releases_its_memory() {
    for _ in 0..100 {
        drop(Buffer::zeros(16));
    }
}

#[test]
fn buffer_travels_to_another_thread() {
    let mut buffer = Buffer::zeros(2);
    buffer.fill(5);

    let handle = thread::spawn(move || buffer.as_slice().to_vec());

    assert_eq!(handle.join().expect("поток не паниковал"), vec![5u8, 5]);
}

#[test]
fn clone_makes_an_independent_copy() {
    let mut buffer = Buffer::zeros(3);
    buffer.fill(1);

    let copy = buffer.clone();
    buffer.fill(2);

    assert_eq!(copy.as_slice(), &[1u8, 1, 1][..]);
    assert_eq!(buffer.as_slice(), &[2u8, 2, 2][..]);
}
