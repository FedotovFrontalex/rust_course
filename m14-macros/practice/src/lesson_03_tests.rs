//! Тесты к задачам урока 14.3: процедурные макросы.

use m14_derive::{answer, describe, field_count, repeat, sum_and_count};

#[test]
fn answer_returns_42() {
    answer!();

    assert_eq!(answer(), 42);
}

#[test]
fn repeat_repeats_the_string() {
    assert_eq!(repeat!("аб", 3), "абабаб");
}

#[test]
fn repeat_of_zero_times_is_empty() {
    assert_eq!(repeat!("x", 0), "");
}

#[test]
fn describe_returns_the_text_of_the_tokens() {
    assert_eq!(describe!(hello), "hello");
    assert_eq!(describe!(1 + 2), "1 + 2");
}

#[test]
fn field_count_counts_named_fields() {
    let count = field_count!(struct Point { x: i32, y: i32 });

    assert_eq!(count, 2);
}

#[test]
fn field_count_counts_tuple_fields() {
    let count = field_count!(struct Pair(i32, i32););

    assert_eq!(count, 2);
}

#[test]
fn field_count_of_a_unit_struct_is_zero() {
    let count = field_count!(struct Marker;);

    assert_eq!(count, 0);
}

#[test]
fn sum_and_count_adds_the_values() {
    assert_eq!(sum_and_count!(1, 2, 3), (6, 3));
}

#[test]
fn sum_and_count_accepts_a_trailing_comma() {
    assert_eq!(sum_and_count!(10, 20,), (30, 2));
}

#[test]
fn sum_and_count_handles_no_values() {
    assert_eq!(sum_and_count!(), (0, 0));
}
