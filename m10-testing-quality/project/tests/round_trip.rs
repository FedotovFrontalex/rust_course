//! Запись и повторное чтение: «что записали, то и прочитали» на данных, выбранных руками.

mod common;

use common::sample;
use settings::Settings;

#[test]
fn set_survives_write_and_read() {
    let mut settings = sample();
    settings.set("server.port", 9000_i64).expect("ключ корректен");

    let again = Settings::parse(&settings.to_text()).expect("запись читается");

    assert_eq!(again, settings);
}

#[test]
fn text_with_special_characters_survives() {
    let mut settings = Settings::default();
    let tricky = "a = b, \"в кавычках\", с запятой";
    settings.set("title", tricky).expect("ключ корректен");

    let again = Settings::parse(&settings.to_text()).expect("запись читается");

    assert_eq!(again.get("title"), Ok(String::from(tricky)));
}

#[test]
fn text_that_looks_like_a_value_of_another_type_stays_text() {
    let mut settings = Settings::default();
    settings.set("app.number", "42").expect("ключ корректен");
    settings.set("app.flag", "true").expect("ключ корректен");
    settings.set("app.quoted", "\"в кавычках\"").expect("ключ корректен");

    let again = Settings::parse(&settings.to_text()).expect("запись читается");

    assert_eq!(again.get("app.number"), Ok(String::from("42")));
    assert_eq!(again.get("app.flag"), Ok(String::from("true")));
    assert_eq!(again.get("app.quoted"), Ok(String::from("\"в кавычках\"")));
    assert_eq!(again, settings);
}

#[test]
fn numbers_keep_their_values() {
    let mut settings = Settings::default();
    settings.set("app.zero", 0_i64).expect("ключ корректен");
    settings.set("app.negative", i64::MIN).expect("ключ корректен");
    settings.set("app.big", i64::MAX).expect("ключ корректен");

    let again = Settings::parse(&settings.to_text()).expect("запись читается");

    assert_eq!(again.get::<i64>("app.zero"), Ok(0));
    assert_eq!(again.get::<i64>("app.negative"), Ok(i64::MIN));
    assert_eq!(again.get::<i64>("app.big"), Ok(i64::MAX));
    assert_eq!(again, settings);
}

#[test]
fn empty_settings_write_an_empty_text() {
    let settings = Settings::default();
    let text = settings.to_text();

    assert_eq!(text, "");
    assert_eq!(Settings::parse(&text), Ok(settings));
}
