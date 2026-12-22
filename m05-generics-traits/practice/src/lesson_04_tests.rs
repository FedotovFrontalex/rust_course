//! Тесты к задачам урока 5.4.

use super::*;

#[test]
fn fahrenheit_converts_from_celsius() {
    let freezing = Fahrenheit::from(Celsius { degrees: 0.0 });
    let boiling = Fahrenheit::from(Celsius { degrees: 100.0 });
    assert!((freezing.degrees - 32.0).abs() < 0.001);
    assert!((boiling.degrees - 212.0).abs() < 0.001);
}

#[test]
fn fahrenheit_works_with_into() {
    let body: Fahrenheit = Celsius { degrees: 37.0 }.into();
    assert!((body.degrees - 98.6).abs() < 0.001);
}

#[test]
fn email_accepts_address_with_at_sign() {
    let email = Email::try_from(String::from("anna@example.ru")).expect("адрес принимается");
    assert_eq!(email.address, "anna@example.ru");
}

#[test]
fn email_rejects_text_without_at_sign() {
    let result = Email::try_from(String::from("boris"));
    assert_eq!(result, Err(String::from("нет знака @")));
}

#[test]
fn percent_accepts_range() {
    assert_eq!(Percent::try_from(0), Ok(Percent { value: 0 }));
    assert_eq!(Percent::try_from(100), Ok(Percent { value: 100 }));
    assert_eq!(Percent::try_from(50).expect("половина").value, 50);
}

#[test]
fn percent_rejects_out_of_range() {
    assert_eq!(
        Percent::try_from(101),
        Err(String::from("проценты вне диапазона от 0 до 100"))
    );
    assert_eq!(
        Percent::try_from(-1),
        Err(String::from("проценты вне диапазона от 0 до 100"))
    );
}

#[test]
fn shout_uppercases_text_and_references() {
    let word = String::from("кот");
    assert_eq!(shout("пёс"), "ПЁС!");
    assert_eq!(shout(&word), "КОТ!");
}

#[test]
fn parse_port_accepts_port() {
    assert_eq!(parse_port(" 8080 "), Ok(8080));
}

#[test]
fn parse_port_reports_range_and_text() {
    assert_eq!(parse_port("70000"), Err(SettingsError::PortOutOfRange));
    assert_eq!(parse_port("кот"), Err(SettingsError::NotANumber));
}
