//! Тесты к задачам урока 4.5.

use super::*;

#[test]
fn safe_divide_returns_quotient() {
    assert_eq!(safe_divide(10, 2), Ok(5));
    assert_eq!(safe_divide(7, 2), Ok(3));
}

#[test]
fn safe_divide_reports_zero_divisor() {
    assert_eq!(safe_divide(1, 0), Err(String::from("деление на ноль")));
}

#[test]
fn parse_age_accepts_numbers_in_range() {
    assert_eq!(parse_age("30"), Ok(30));
    assert_eq!(parse_age("150"), Ok(150));
    assert_eq!(parse_age("0"), Ok(0));
}

#[test]
fn parse_age_rejects_numbers_out_of_range() {
    assert_eq!(parse_age("151"), Err(String::from("возраст вне диапазона")));
    assert_eq!(parse_age("-1"), Err(String::from("возраст вне диапазона")));
}

#[test]
fn parse_age_reports_not_a_number() {
    let error = parse_age("кот").unwrap_err();
    assert!(error.starts_with("не число"));
}

#[test]
fn first_number_skips_non_numbers() {
    assert_eq!(first_number(&["кот", "7", "9"]), Ok(7));
}

#[test]
fn first_number_reports_absence() {
    assert_eq!(
        first_number(&["кот", "пёс"]),
        Err(String::from("нет чисел"))
    );
    assert_eq!(first_number(&[]), Err(String::from("нет чисел")));
}

#[test]
fn port_from_reads_number() {
    assert_eq!(port_from("9000"), 9000);
    assert_eq!(port_from(" 80 "), 80);
}

#[test]
fn port_from_falls_back_to_default() {
    assert_eq!(port_from("много"), 8080);
    assert_eq!(port_from("70000"), 8080);
}

#[test]
fn parse_pair_reads_two_numbers() {
    assert_eq!(parse_pair("3 4"), Ok((3, 4)));
    assert_eq!(parse_pair("  3 4 "), Ok((3, 4)));
}

#[test]
fn parse_pair_reports_bad_input() {
    assert_eq!(parse_pair("3"), Err(String::from("нет пробела")));
    assert_eq!(
        parse_pair("кот 4"),
        Err(String::from("первое число не разобрано"))
    );
    assert_eq!(
        parse_pair("3 кот"),
        Err(String::from("второе число не разобрано"))
    );
}
