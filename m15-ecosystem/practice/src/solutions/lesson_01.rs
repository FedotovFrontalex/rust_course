//! Эталонные решения задач урока 15.1. «Сериализация».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_01`.

use std::fmt;

use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

/// Точка на плоскости (задача 1).
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

/// Задача 1. Записывает точку компактным JSON: `{"x":1,"y":2}`.
pub fn point_json(point: &Point) -> String {
    serde_json::to_string(point).expect("точка сериализуется")
}

/// Задача 1. Читает точку из JSON.
pub fn parse_point(text: &str) -> Result<Point, serde_json::Error> {
    serde_json::from_str(text)
}

/// Профиль пользователя (задача 2).
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: u64,
    pub display_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bio: Option<String>,
}

/// Задача 2. Записывает профиль в JSON с именами в `camelCase`.
pub fn user_json(user: &User) -> String {
    serde_json::to_string(user).expect("профиль сериализуется")
}

/// Задача 2. Читает профиль из JSON.
pub fn parse_user(text: &str) -> Result<User, serde_json::Error> {
    serde_json::from_str(text)
}

/// Фигура с внутренней меткой `kind` (задача 3).
#[derive(Debug, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
}

/// Задача 3. Читает фигуру из JSON и возвращает её площадь.
pub fn area(text: &str) -> Result<f64, serde_json::Error> {
    let shape: Shape = serde_json::from_str(text)?;
    Ok(match shape {
        Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
        Shape::Rectangle { width, height } => width * height,
    })
}

/// Оценка от 0 до 100 (задача 4).
#[derive(Debug, PartialEq)]
pub struct Score(pub u8);

/// Визитёр, который принимает целое число от 0 до 100 (задача 4).
struct ScoreVisitor;

impl<'de> Visitor<'de> for ScoreVisitor {
    type Value = Score;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("целое число от 0 до 100")
    }

    fn visit_u64<E>(self, value: u64) -> Result<Score, E>
    where
        E: de::Error,
    {
        if value <= 100 {
            Ok(Score(value as u8))
        } else {
            Err(E::custom("оценка должна быть от 0 до 100"))
        }
    }
}

impl<'de> Deserialize<'de> for Score {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_u8(ScoreVisitor)
    }
}

/// Задача 4. Читает оценку из JSON с целым числом от 0 до 100.
pub fn parse_score(text: &str) -> Result<Score, serde_json::Error> {
    serde_json::from_str(text)
}

/// Адрес сервера (задача 5).
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Server {
    pub host: String,
    pub port: u16,
}

/// Конфигурация программы (задача 5).
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Config {
    pub server: Server,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log_file: Option<String>,
}

/// Задача 5 со звёздочкой. Записывает конфигурацию в TOML.
pub fn config_toml(config: &Config) -> Result<String, toml::ser::Error> {
    toml::to_string(config)
}

/// Задача 5 со звёздочкой. Читает конфигурацию из TOML.
pub fn parse_config(text: &str) -> Result<Config, toml::de::Error> {
    toml::from_str(text)
}

#[cfg(test)]
#[path = "../lesson_01_tests.rs"]
mod tests;
