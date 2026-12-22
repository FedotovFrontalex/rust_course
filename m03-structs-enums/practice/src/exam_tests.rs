//! Тесты к практическим задачам экзамена по модулю 3.

use super::*;

#[test]
fn span_length_counts_whole_numbers() {
    let span = Span { start: 3, end: 5 };
    assert_eq!(span.length(), 3);
    assert_eq!(Span::point(7).length(), 1);
}

#[test]
fn span_contains_checks_both_bounds() {
    let span = Span { start: 3, end: 5 };
    assert!(span.contains(3));
    assert!(span.contains(4));
    assert!(span.contains(5));
    assert!(!span.contains(2));
    assert!(!span.contains(6));
}

#[test]
fn span_point_is_single_number() {
    let span = Span::point(9);
    assert_eq!(span.start, 9);
    assert_eq!(span.end, 9);
    assert!(span.contains(9));
    assert!(!span.contains(8));
}

#[test]
fn area_handles_every_variant() {
    assert!((area(&Figure::Rectangle(3.0, 4.0)) - 12.0).abs() < 0.0001);
    assert!((area(&Figure::Circle(1.0)) - 3.1416).abs() < 0.001);
    assert_eq!(area(&Figure::Nothing), 0.0);
}

#[test]
fn first_negative_returns_first_match() {
    assert_eq!(first_negative(&[3, -8, 1, -2]), Some(-8));
    assert_eq!(first_negative(&[1, 2]), None);
    assert_eq!(first_negative(&[]), None);
}
