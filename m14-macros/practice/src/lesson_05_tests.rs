//! Тесты к задачам урока 14.5: атрибутные и функциональные макросы (задачи 1–4).

use m14_derive::{alias, constants, matrix, times};

constants!(MAX_SPEED = 300, MIN_SPEED = 10,);

#[alias(add)]
fn plus(a: i32, b: i32) -> i32 {
    a + b
}

#[times(3)]
fn greeting() -> &'static str {
    "привет"
}

#[test]
fn matrix_repeats_one_value() {
    assert_eq!(matrix![0; 2; 3], vec![vec![0, 0, 0], vec![0, 0, 0]]);
    assert_eq!(matrix![7; 1; 2], vec![vec![7, 7]]);
}

#[test]
fn constants_creates_constants() {
    assert_eq!(MAX_SPEED, 300);
    assert_eq!(MIN_SPEED, 10);
}

#[test]
fn alias_calls_the_original_function() {
    assert_eq!(plus(1, 2), 3);
    assert_eq!(add(2, 3), 5);
}

#[test]
fn times_calls_the_function_several_times() {
    assert_eq!(greeting(), vec!["привет", "привет", "привет"]);
}
