//! Тесты к практическим задачам экзамена Модуля 18.

use super::*;

#[test]
fn linear_finds_in_unsorted_data() {
    let data = [5, 3, 1, 4, 2];
    assert_eq!(linear_search(&data, 4), Some(3));
    assert_eq!(linear_search(&data, 99), None);
}

#[test]
fn binary_finds_in_sorted_data() {
    let data = [1, 2, 3, 4, 5];
    assert_eq!(binary_search(&data, 4), Some(3));
    assert_eq!(binary_search(&data, 99), None);
}

#[test]
fn build_output_collects_lines() {
    let result = build_output(3);
    assert!(result.contains("строка 0"));
    assert!(result.contains("строка 2"));
    assert_eq!(result.lines().count(), 3);
}

#[test]
fn tight_is_smaller_than_wide() {
    let wide = Wide {
        flag: true,
        number: 1,
        flag2: false,
    };
    let tight = Tight {
        number: wide.number,
        flag: wide.flag,
        flag2: wide.flag2,
    };
    assert!(std::mem::size_of::<Tight>() < std::mem::size_of::<Wide>());
    assert_eq!(wide.number, tight.number);
}

#[test]
fn results_match_true_for_identical_lists() {
    let a = vec![Entry {
        key: String::from("имя"),
        value: String::from("тест"),
    }];
    let b = a.clone();
    assert!(results_match(&a, &b));
}

#[test]
fn results_match_false_for_different_value() {
    let a = vec![Entry {
        key: String::from("имя"),
        value: String::from("тест"),
    }];
    let b = vec![Entry {
        key: String::from("имя"),
        value: String::from("другое"),
    }];
    assert!(!results_match(&a, &b));
}

#[test]
fn results_match_false_for_different_length() {
    let a = vec![Entry {
        key: String::from("имя"),
        value: String::from("тест"),
    }];
    assert!(!results_match(&a, &[]));
}
