//! Тесты к практическим задачам экзамена Модуля 15.

use std::time::Duration;

use argon2::password_hash::PasswordHasher;
use clap::Parser;

use super::*;

/// Запись с отпечатком, хешированным параметрами `m_cost` и `t_cost` (одна ветка).
fn stored_with(login: &str, m_cost: u32, t_cost: u32) -> Stored {
    let params = argon2::Params::new(m_cost, t_cost, 1, None).expect("параметры корректны");
    let hasher = argon2::Argon2::new(
        argon2::Algorithm::default(),
        argon2::Version::default(),
        params,
    );
    let password_hash = hasher
        .hash_password("пароль".as_bytes())
        .expect("соль получена")
        .to_string();
    Stored {
        login: String::from(login),
        password_hash,
    }
}

#[test]
fn temperature_serializes_both_scales() {
    let json = serde_json::to_value(Temperature { celsius: 20.0 }).expect("сериализуется");
    assert_eq!(json["celsius"].as_f64(), Some(20.0));
    assert_eq!(json["fahrenheit"].as_f64(), Some(68.0));
    let object = json.as_object().expect("это объект");
    assert_eq!(object.len(), 2);
}

#[test]
fn minus_forty_matches_in_both_scales() {
    let json = serde_json::to_value(Temperature { celsius: -40.0 }).expect("сериализуется");
    assert_eq!(json["fahrenheit"].as_f64(), Some(-40.0));
}

#[test]
fn boiling_point_reads_212() {
    let json = serde_json::to_value(Temperature { celsius: 100.0 }).expect("сериализуется");
    assert_eq!(json["fahrenheit"].as_f64(), Some(212.0));
}

#[test]
fn json_string_lists_the_fields_in_order() {
    let text = serde_json::to_string(&Temperature { celsius: 0.0 }).expect("сериализуется");
    assert_eq!(text, r#"{"celsius":0.0,"fahrenheit":32.0}"#);
}

#[test]
fn spans_read_seconds_minutes_hours() {
    let cases = [("90s", 90), ("5m", 300), ("2h", 7200), ("0s", 0)];
    for (text, seconds) in cases {
        assert_eq!(parse_span(text), Ok(Duration::from_secs(seconds)), "{text}");
    }
}

#[test]
fn spans_reject_broken_input() {
    let broken = ["90", "1x", "5m30s", "-5s", "", "S", "90S"];
    for text in broken {
        assert!(parse_span(text).is_err(), "{text}");
    }
}

#[test]
fn cli_reads_the_timeout_flag() {
    let cli = Cli::try_parse_from(["timer", "--timeout", "5m"]).expect("аргументы корректны");
    assert_eq!(cli.timeout, Duration::from_secs(300));
    let cli = Cli::try_parse_from(["timer", "--timeout=2h"]).expect("аргументы корректны");
    assert_eq!(cli.timeout, Duration::from_secs(7200));
}

#[test]
fn cli_rejects_a_broken_span() {
    let error = Cli::try_parse_from(["timer", "--timeout", "90"]).expect_err("нет единицы");
    assert!(error.to_string().contains("s, m или h"), "{}", error);
}

#[test]
fn weak_lists_the_cheap_and_broken_hashes() {
    let store = [
        stored_with("anna", 64, 2),
        stored_with("bob", 19_456, 2),
        Stored {
            login: String::from("carol"),
            password_hash: String::from("пароль"),
        },
    ];
    assert_eq!(weak_hashes(&store), ["anna", "carol"]);
}

#[test]
fn fewer_passes_are_weak_too() {
    let store = [stored_with("dan", 19_456, 1)];
    assert_eq!(weak_hashes(&store), ["dan"]);
}

#[test]
fn strong_hashes_pass_the_policy() {
    let store = [stored_with("erin", 19_456, 2)];
    assert_eq!(weak_hashes(&store), Vec::<&str>::new());
}

#[test]
fn empty_store_gives_an_empty_report() {
    assert_eq!(weak_hashes(&[]), Vec::<&str>::new());
}

#[test]
fn the_report_keeps_the_store_order() {
    let store = [stored_with("zoe", 64, 2), stored_with("adam", 64, 1)];
    assert_eq!(weak_hashes(&store), ["zoe", "adam"]);
}
