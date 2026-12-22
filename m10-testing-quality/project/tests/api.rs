//! Сценарии открытого интерфейса: глазами программы, которая подключает библиотеку.

mod common;

use common::sample;
use settings::Settings;

#[test]
fn reads_values_of_every_type() {
    let settings = sample();

    assert_eq!(settings.get::<i64>("server.port"), Ok(8080));
    assert_eq!(settings.get::<bool>("app.debug"), Ok(true));
    assert_eq!(settings.get("server.host"), Ok(String::from("localhost")));
    assert_eq!(settings.get("title"), Ok(String::from("демонстрация")));
}

#[test]
fn missing_and_invalid_keys_are_told_apart() {
    let settings = sample();

    let missing = settings.get::<i64>("app.timeout").expect_err("параметра нет");
    assert_eq!(missing.to_string(), "параметр «app.timeout» не найден");

    let invalid = settings.get::<i64>("a.b.c").expect_err("имя с двумя точками");
    assert_eq!(invalid.to_string(), "некорректное имя ключа «a.b.c»");
    assert!(settings.raw("").is_err());
}

#[test]
fn wrong_type_names_both_types() {
    let settings = sample();

    let error = settings.get::<i64>("server.host").expect_err("это текст");

    assert_eq!(
        error.to_string(),
        "неверный тип: ожидалось: целое число; найдено: текст"
    );
    let cause = std::error::Error::source(&error).expect("у ошибки есть причина");
    assert_eq!(cause.to_string(), "ожидалось: целое число; найдено: текст");
}

#[test]
fn set_creates_sections_and_replaces_values() {
    let mut settings = Settings::default();

    settings.set("server.port", 9000_i64).expect("ключ корректен");
    settings.set("server.port", 9001_i64).expect("ключ корректен");
    settings.set("app.debug", true).expect("ключ корректен");

    assert_eq!(settings.get::<i64>("server.port"), Ok(9001));
    assert_eq!(
        settings.section_names().collect::<Vec<_>>(),
        ["app", "server"]
    );

    let error = settings.set("bad..key", 1_i64).expect_err("имя с двумя точками");
    assert_eq!(error.to_string(), "некорректное имя ключа «bad..key»");
}

#[test]
fn lists_sections_and_entries_in_order() {
    let settings = sample();

    assert_eq!(
        settings.section_names().collect::<Vec<_>>(),
        ["app", "server"]
    );

    let mut app = settings.entries("app").expect("секция есть");
    let first = app.next().map(|(key, value)| (key, format!("{value:?}")));
    assert_eq!(first, Some(("debug", String::from("Flag(true)"))));
    let second = app.next().map(|(key, value)| (key, format!("{value:?}")));
    assert_eq!(second, Some(("retries", String::from("Number(3)"))));
    assert_eq!(app.next(), None);
    assert!(settings.entries("no-such-section").is_none());
}

#[test]
fn root_parameters_come_first_in_the_text() {
    let text = sample().to_text();

    assert!(
        text.starts_with("title = \"демонстрация\"\n\n[app]\n"),
        "{text}"
    );
    assert!(text.ends_with("port = 8080\n\n"), "{text}");
}
