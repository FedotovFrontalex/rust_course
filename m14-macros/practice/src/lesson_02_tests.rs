//! Тесты к задачам урока 14.2: гигиена, рекурсия и отладка.

#[test]
fn swap_exchanges_two_variables() {
    let (mut left, mut right) = (1, 2);

    swap!(left, right);

    assert_eq!((left, right), (2, 1));
}

#[test]
fn swap_leaves_a_variable_named_temp_alone() {
    let (mut left, mut right, temp) = (1, 2, 99);

    swap!(left, right);

    assert_eq!((left, right, temp), (2, 1, 99));
}

#[test]
fn swap_works_with_strings() {
    let (mut first, mut second) = (String::from("а"), String::from("б"));

    swap!(first, second);

    assert_eq!((first, second), (String::from("б"), String::from("а")));
}

#[test]
fn sum_squares_adds_every_square() {
    assert_eq!(sum_squares!(2, 3, 4), 29);
}

#[test]
fn sum_squares_accepts_a_single_value() {
    assert_eq!(sum_squares!(5,), 25);
}

#[test]
fn sum_squares_of_nothing_is_zero() {
    assert_eq!(sum_squares!(), 0);
}

#[test]
fn all_equal_accepts_equal_values() {
    let (first, second, third) = (1, 1, 1);

    assert!(all_equal!(first, second, third));
}

#[test]
fn all_equal_rejects_a_different_value() {
    let (first, second, third) = (1, 1, 2);

    assert!(!all_equal!(first, second, third));
}

#[test]
fn all_equal_accepts_two_words() {
    let (left, right) = ("а", "а");

    assert!(all_equal!(left, right));
}

#[test]
fn with_value_runs_the_body_with_the_new_value() {
    let mut level = 1;
    let doubled = with_value!(level, 10, { level * 2 });

    assert_eq!(doubled, 20);
}

#[test]
fn with_value_restores_the_variable() {
    let mut level = 1;
    with_value!(level, 10, { level * 2 });

    assert_eq!(level, 1);
}

#[test]
fn with_value_keeps_its_helpers_private() {
    let (saved, result) = (7, 9);
    let mut level = 1;

    with_value!(level, 5, {});

    assert_eq!((level, saved, result), (1, 7, 9));
}

#[test]
fn sum_nested_adds_flat_numbers() {
    assert_eq!(sum_nested!(1, 2, 3), 6);
}

#[test]
fn sum_nested_descends_into_lists() {
    assert_eq!(sum_nested!([1, [2, 3]], [[4]], 5), 15);
}

#[test]
fn sum_nested_accepts_an_empty_list() {
    assert_eq!(sum_nested!([]), 0);
}
