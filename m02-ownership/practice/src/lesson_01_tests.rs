//! Тесты к задачам урока 2.1.

use super::*;

#[test]
fn text_on_heap_returns_string() {
    assert_eq!(text_on_heap(), "Куча");
}

#[test]
fn len_and_capacity_returns_six_and_fifty() {
    assert_eq!(len_and_capacity(), (6, 50));
}

#[test]
fn scoped_counter_returns_fifteen() {
    assert_eq!(scoped_counter(), 15);
}

#[test]
fn size_report_counts_bytes() {
    assert_eq!(size_report(), (3, 6));
}
