//! Тесты к задачам урока 3.5.

use super::*;

#[test]
fn axis_name_locates_point() {
    assert_eq!(axis_name(&Point { x: 0, y: 0 }), "центр");
    assert_eq!(axis_name(&Point { x: 0, y: 5 }), "ось Y");
    assert_eq!(axis_name(&Point { x: 3, y: 0 }), "ось X");
    assert_eq!(axis_name(&Point { x: -2, y: 7 }), "между осями");
}

#[test]
fn sign_class_uses_guards() {
    assert_eq!(sign_class(-7), "минус");
    assert_eq!(sign_class(0), "ноль");
    assert_eq!(sign_class(8), "чётный плюс");
    assert_eq!(sign_class(9), "нечётный плюс");
}

#[test]
fn is_agreement_accepts_three_spellings() {
    assert!(is_agreement("да"));
    assert!(is_agreement("yes"));
    assert!(is_agreement("y"));
    assert!(!is_agreement("нет"));
    assert!(!is_agreement("Y"));
}

#[test]
fn double_positive_doubles_only_positive() {
    assert_eq!(double_positive(Some(5)), Some(10));
    assert_eq!(double_positive(Some(-3)), Some(-3));
    assert_eq!(double_positive(Some(0)), Some(0));
    assert_eq!(double_positive(None), None);
}

#[test]
fn reverse_reverses_characters() {
    assert_eq!(reverse("кот"), "ток");
    assert_eq!(reverse(""), "");
    assert_eq!(reverse("аб в"), "в ба");
}
