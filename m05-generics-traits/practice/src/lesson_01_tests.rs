//! Тесты к задачам урока 5.1.

use super::*;

fn double(value: i32) -> i32 {
    value * 2
}

fn length(text: String) -> usize {
    text.chars().count()
}

#[test]
fn twice_duplicates_value() {
    assert_eq!(twice(5), (5, 5));
    let copy = twice(String::from("кот"));
    assert_eq!(copy, (String::from("кот"), String::from("кот")));
}

#[test]
fn max_of_returns_larger() {
    assert_eq!(max_of(3, 9), 9);
    assert_eq!(max_of('а', 'я'), 'я');
    let larger = max_of(String::from("кот"), String::from("пёс"));
    assert_eq!(larger, String::from("пёс"));
}

#[test]
fn triple_rotates_values() {
    let mut numbers = Triple::new(1, 2, 3);
    numbers.rotate();
    assert_eq!(numbers.first, 2);
    assert_eq!(numbers.second, 3);
    assert_eq!(numbers.third, 1);
    numbers.rotate();
    numbers.rotate();
    assert_eq!(numbers.first, 1);
}

#[test]
fn triple_sums_numbers() {
    assert_eq!(Triple::new(10, 20, 12).sum(), 42);
}

#[test]
fn triple_works_with_strings() {
    let mut words = Triple::new(String::from("а"), String::from("б"), String::from("в"));
    words.rotate();
    assert_eq!(words.third, "а");
}

#[test]
fn first_index_finds_first_match() {
    assert_eq!(first_index(&[3, 1, 3], &3), Some(0));
    assert_eq!(first_index(&[3, 1, 3], &1), Some(1));
}

#[test]
fn first_index_reports_absence() {
    assert_eq!(first_index(&["кот", "пёс"], &"слон"), None);
    assert_eq!(first_index(&[3, 1], &7), None);
}

#[test]
fn holder_map_changes_type() {
    assert_eq!(Holder::new(5).map(double).into_inner(), 10);
    let sizes = Holder::new(String::from("кот")).map(length);
    assert_eq!(sizes.into_inner(), 3);
}
