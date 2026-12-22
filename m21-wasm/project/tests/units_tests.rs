//! Интеграционные тесты чистой логики конвертации.

use unit_converter::{convert, error_text, ConvertError};

#[test]
fn temperature_converts_both_ways() {
    let expected = (convert(100.0, "celsius", "fahrenheit").expect("тепло") - 212.0).abs();
    assert!(expected < 1e-9);
    let back = (convert(212.0, "fahrenheit", "celsius").expect("обратно") - 100.0).abs();
    assert!(back < 1e-9);
}

#[test]
fn distance_converts_kilometers_and_miles() {
    let miles = convert(10.0, "km", "mile").expect("мили");
    assert!((miles - 6.213_71).abs() < 1e-4);
    let km = convert(1.0, "mile", "km").expect("километры");
    assert!((km - 1.609_34).abs() < 1e-4);
}

#[test]
fn cross_family_is_an_error() {
    assert_eq!(
        convert(1.0, "celsius", "mile"),
        Err(ConvertError::IncompatibleUnits)
    );
}

#[test]
fn unknown_unit_names_the_culprit() {
    assert_eq!(
        convert(1.0, "лонна", "km"),
        Err(ConvertError::UnknownUnit {
            name: String::from("лонна"),
        })
    );
    assert_eq!(
        error_text(&ConvertError::UnknownUnit {
            name: String::from("лонна"),
        }),
        "неизвестная единица: лонна"
    );
}
