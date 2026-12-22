//! Тесты к задачам урока 5.6.

use super::*;
use std::error::Error;

#[test]
fn math_error_messages() {
    assert_eq!(MathError::DivisionByZero.to_string(), "деление на ноль");
    let error = MathError::NegativeRoot(-4.0);
    assert_eq!(error.to_string(), "корень из отрицательного числа: -4");
}

#[test]
fn divide_reports_zero() {
    assert_eq!(divide(10, 2), Ok(5));
    assert_eq!(divide(1, 0), Err(MathError::DivisionByZero));
}

#[test]
fn sqrt_rejects_negative() {
    assert_eq!(sqrt(9.0), Ok(3.0));
    assert_eq!(sqrt(-1.0), Err(MathError::NegativeRoot(-1.0)));
}

#[test]
fn parse_age_reports_errors() {
    assert!(matches!(parse_age("30"), Ok(30)));
    assert!(matches!(parse_age("300"), Err(SettingsError::OutOfRange(300))));
    assert!(matches!(parse_age("кот"), Err(SettingsError::NotANumber(_))));
}

#[test]
fn settings_error_messages() {
    let bad = parse_age("кот").expect_err("должна быть ошибка");
    assert!(bad.to_string().starts_with("возраст должен быть числом"));
    let range = parse_age("300").expect_err("должна быть ошибка");
    assert_eq!(range.to_string(), "возраст вне диапазона: 300");
}

#[test]
fn source_points_to_cause() {
    let error = parse_age("кот").expect_err("должна быть ошибка");
    assert!(error.source().is_some());
    let other = parse_age("300").expect_err("должна быть ошибка");
    assert!(other.source().is_none());
}

#[test]
fn load_number_reads_file() {
    let file = std::env::temp_dir().join("rust-course-m05-number.txt");
    std::fs::write(&file, " 42 ").expect("не удалось создать временный файл");
    let path = file.to_str().expect("путь — корректный UTF-8");
    let number = load_number(path);
    std::fs::remove_file(&file).expect("не удалось удалить временный файл");
    assert_eq!(number.expect("число читается"), 42);
}

#[test]
fn load_number_reports_missing_file() {
    assert!(load_number("rust-course-m05-absent.txt").is_err());
}
