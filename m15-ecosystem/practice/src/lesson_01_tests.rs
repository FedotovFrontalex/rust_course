//! Тесты к задачам урока 15.1. «Сериализация».

use super::*;

#[test]
fn point_json_is_compact() {
    let point = Point { x: 1, y: 2 };

    assert_eq!(point_json(&point), r#"{"x":1,"y":2}"#);
}

#[test]
fn point_survives_a_round_trip() {
    let point = Point { x: -5, y: 40 };

    assert_eq!(parse_point(&point_json(&point)).expect("точка читается"), point);
}

#[test]
fn point_without_a_field_is_a_data_error() {
    let error = parse_point(r#"{"y": 2}"#).unwrap_err();

    assert!(error.is_data());
}

#[test]
fn user_omits_an_empty_bio() {
    let user = User {
        id: 7,
        display_name: String::from("Анна"),
        bio: None,
    };

    assert_eq!(user_json(&user), r#"{"id":7,"displayName":"Анна"}"#);
}

#[test]
fn user_keeps_a_filled_bio() {
    let user = User {
        id: 7,
        display_name: String::from("Анна"),
        bio: Some(String::from("привет")),
    };

    assert_eq!(
        user_json(&user),
        r#"{"id":7,"displayName":"Анна","bio":"привет"}"#
    );
}

#[test]
fn user_gets_none_for_a_missing_bio() {
    let user = parse_user(r#"{"id": 7, "displayName": "Анна"}"#).expect("профиль читается");

    assert_eq!(user.id, 7);
    assert_eq!(user.display_name, "Анна");
    assert_eq!(user.bio, None);
}

#[test]
fn area_of_a_circle() {
    let area = area(r#"{"kind": "circle", "radius": 2.0}"#).expect("круг читается");

    assert!((area - 12.566370614359172).abs() < 1e-9);
}

#[test]
fn area_of_a_rectangle() {
    let area = area(r#"{"kind": "rectangle", "width": 3.0, "height": 4.0}"#).expect("прямоугольник читается");

    assert_eq!(area, 12.0);
}

#[test]
fn unknown_shape_is_a_data_error() {
    let error = area(r#"{"kind": "triangle"}"#).unwrap_err();

    assert!(error.is_data());
}

#[test]
fn score_accepts_the_boundaries() {
    assert_eq!(parse_score("0").expect("нижняя граница принята"), Score(0));
    assert_eq!(parse_score("100").expect("верхняя граница принята"), Score(100));
}

#[test]
fn score_rejects_values_above_the_limit() {
    let error = parse_score("101").unwrap_err();

    assert!(error.to_string().contains("от 0 до 100"));
}

#[test]
fn score_rejects_negative_values() {
    assert!(parse_score("-1").is_err());
}

#[test]
fn score_rejects_other_types() {
    assert!(parse_score("\"5\"").is_err());
}

fn sample_config(log_file: Option<&str>) -> Config {
    Config {
        server: Server {
            host: String::from("localhost"),
            port: 8080,
        },
        log_file: log_file.map(String::from),
    }
}

#[test]
fn config_is_written_as_toml() {
    let text = config_toml(&sample_config(None)).expect("конфигурация записана");

    assert!(text.contains("[server]\n"));
    assert!(text.contains("host = \"localhost\"\n"));
    assert!(text.contains("port = 8080\n"));
    assert!(!text.contains("log_file"));
}

#[test]
fn config_keeps_the_log_file_before_tables() {
    let text = config_toml(&sample_config(Some("app.log"))).expect("конфигурация записана");
    let log_position = text.find("log_file = \"app.log\"").expect("ключ записан");
    let table_position = text.find("[server]").expect("таблица записана");

    assert!(log_position < table_position);
}

#[test]
fn config_is_read_back() {
    let text = "log_file = \"app.log\"\n\n[server]\nhost = \"localhost\"\nport = 8080\n";
    let config = parse_config(text).expect("конфигурация читается");

    assert_eq!(config.server.host, "localhost");
    assert_eq!(config.server.port, 8080);
    assert_eq!(config.log_file.as_deref(), Some("app.log"));
}
