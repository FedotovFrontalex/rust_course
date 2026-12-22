//! Тесты к задачам урока 10.1: классы эквивалентности и границы.

use super::*;

#[test]
fn triangle_classes() {
    assert_eq!(triangle_kind(3, 3, 3), "равносторонний");
    assert_eq!(triangle_kind(5, 5, 8), "равнобедренный");
    assert_eq!(triangle_kind(5, 8, 5), "равнобедренный");
    assert_eq!(triangle_kind(3, 4, 5), "разносторонний");
    assert_eq!(triangle_kind(1, 2, 10), "не треугольник");
    assert_eq!(triangle_kind(0, 4, 4), "не треугольник");
    assert_eq!(triangle_kind(2, 3, 5), "не треугольник");
}

#[test]
fn grade_boundaries() {
    assert_eq!(grade(0), Some("неудовлетворительно"));
    assert_eq!(grade(59), Some("неудовлетворительно"));
    assert_eq!(grade(60), Some("удовлетворительно"));
    assert_eq!(grade(74), Some("удовлетворительно"));
    assert_eq!(grade(75), Some("хорошо"));
    assert_eq!(grade(89), Some("хорошо"));
    assert_eq!(grade(90), Some("отлично"));
    assert_eq!(grade(100), Some("отлично"));
    assert_eq!(grade(101), None);
}

#[test]
fn shipping_cost_boundaries() {
    assert_eq!(shipping_cost(3, 500), 100);
    assert_eq!(shipping_cost(5, 1000), 100);
    assert_eq!(shipping_cost(6, 1000), 150);
    assert_eq!(shipping_cost(5, 1001), 130);
    assert_eq!(shipping_cost(5, 1500), 130);
    assert_eq!(shipping_cost(5, 1501), 160);
    assert_eq!(shipping_cost(7, 2000), 260);
}

#[test]
fn leap_year_rules() {
    assert!(!is_leap_year(2023));
    assert!(is_leap_year(2024));
    assert!(!is_leap_year(1900));
    assert!(is_leap_year(2000));
}

#[test]
fn starred_roman_numerals() {
    assert_eq!(roman(1), Some(String::from("I")));
    assert_eq!(roman(9), Some(String::from("IX")));
    assert_eq!(roman(40), Some(String::from("XL")));
    assert_eq!(roman(1987), Some(String::from("MCMLXXXVII")));
    assert_eq!(roman(3999), Some(String::from("MMMCMXCIX")));
    assert_eq!(roman(0), None);
    assert_eq!(roman(4000), None);
}
