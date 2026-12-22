//! Тесты к задачам урока 4.6.

use super::*;

#[test]
fn grade_returns_category() {
    assert_eq!(grade(50), Ok("неудовлетворительно"));
    assert_eq!(grade(70), Ok("удовлетворительно"));
    assert_eq!(grade(85), Ok("хорошо"));
    assert_eq!(grade(100), Ok("отлично"));
}

#[test]
fn grade_rejects_points_out_of_range() {
    assert_eq!(
        grade(-1),
        Err(String::from("баллы вне диапазона от 0 до 100"))
    );
    assert_eq!(
        grade(101),
        Err(String::from("баллы вне диапазона от 0 до 100"))
    );
}

#[test]
fn count_numbers_counts_parseable() {
    assert_eq!(count_numbers(&["10", "кот", "20"]), 2);
    assert_eq!(count_numbers(&[]), 0);
}

#[test]
fn sum_all_adds_numbers() {
    assert_eq!(sum_all(&["10", "20", "12"]), Ok(42));
    assert_eq!(sum_all(&[]), Ok(0));
}

#[test]
fn sum_all_reports_first_bad_line() {
    assert_eq!(
        sum_all(&["10", "кот"]),
        Err(String::from("строка 2 — не число"))
    );
}

#[test]
fn nth_positive_returns_number() {
    assert_eq!(nth_positive(&[-5, 3, 7, -1, 2], 2), Ok(7));
}

#[test]
fn nth_positive_reports_absence() {
    assert_eq!(
        nth_positive(&[-5, 3], 3),
        Err(String::from("положительных чисел меньше, чем 3"))
    );
}

#[test]
#[should_panic(expected = "нумерация начинается с единицы, получено 0")]
fn nth_positive_rejects_zero() {
    nth_positive(&[1, 2], 0);
}

#[test]
fn parse_date_reads_date() {
    assert_eq!(parse_date("2024.05.17"), Ok((2024, 5, 17)));
}

#[test]
fn parse_date_reports_bad_input() {
    assert_eq!(
        parse_date("2024-05-17"),
        Err(String::from("нужны три части: год, месяц, день"))
    );
    assert_eq!(
        parse_date("2024.13.17"),
        Err(String::from("месяц вне диапазона от 1 до 12"))
    );
    assert_eq!(
        parse_date("2024.05.32"),
        Err(String::from("день вне диапазона от 1 до 31"))
    );
}
