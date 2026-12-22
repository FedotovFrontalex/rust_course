//! Тесты к практическим задачам экзамена по модулю 5.

use super::*;
use std::error::Error;

#[test]
fn priced_books_and_toys() {
    let book = Book { pages: 120 };
    let toy = Toy { size: 2 };
    assert_eq!(book.price(), 340);
    assert_eq!(toy.price(), 600);
}

#[test]
fn total_price_adds_items() {
    let books = [Book { pages: 100 }, Book { pages: 50 }];
    assert_eq!(total_price(&books), 500);
}

#[test]
fn parse_number_reports_empty_and_text() {
    assert_eq!(parse_number(" 42 ").expect("число"), 42);
    let empty = parse_number("   ");
    assert!(matches!(empty, Err(ParseError::Empty)));
    let broken = parse_number("кот");
    assert!(matches!(broken, Err(ParseError::NotANumber(_))));
}

#[test]
fn parse_error_prints_and_points_to_cause() {
    let empty = parse_number("").expect_err("пустой ввод");
    assert_eq!(empty.to_string(), "пустой ввод");
    assert!(empty.source().is_none());
    let broken = parse_number("кот").expect_err("не число");
    assert_eq!(
        broken.to_string(),
        "не число: invalid digit found in string"
    );
    assert!(broken.source().is_some());
}

#[test]
fn mark_accepts_range_and_prints() {
    let top = Mark::try_from(5).expect("пятёрка принимается");
    assert_eq!(top.to_string(), "оценка 5");
    assert!(Mark::try_from(1).is_err());
    assert!(Mark::try_from(6).is_err());
}
