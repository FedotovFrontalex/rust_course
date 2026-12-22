//! Задачи урока 15.1. «Сериализация».
//!
//! Проверка из папки `practice`: `cargo test lesson_01`.
//!
//! Типы уже описаны, но без `derive` и атрибутов `serde`: добавьте их
//! и напишите функции. Задача 5 — со звёздочкой.

/// Точка на плоскости (задача 1).
#[derive(Debug, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

/// Задача 1. Записывает точку компактным JSON: `{"x":1,"y":2}`.
#[allow(unused_variables)]
pub fn point_json(point: &Point) -> String {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 1. Читает точку из JSON.
#[allow(unused_variables)]
pub fn parse_point(text: &str) -> Result<Point, serde_json::Error> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Профиль пользователя (задача 2).
#[derive(Debug, PartialEq)]
pub struct User {
    pub id: u64,
    pub display_name: String,
    pub bio: Option<String>,
}

/// Задача 2. Записывает профиль в JSON с именами в `camelCase`.
#[allow(unused_variables)]
pub fn user_json(user: &User) -> String {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 2. Читает профиль из JSON.
#[allow(unused_variables)]
pub fn parse_user(text: &str) -> Result<User, serde_json::Error> {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Фигура с внутренней меткой `kind` (задача 3).
#[derive(Debug, PartialEq)]
pub enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
}

/// Задача 3. Читает фигуру из JSON и возвращает её площадь.
#[allow(unused_variables)]
pub fn area(text: &str) -> Result<f64, serde_json::Error> {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Оценка от 0 до 100 (задача 4).
#[derive(Debug, PartialEq)]
pub struct Score(pub u8);

/// Задача 4. Читает оценку из JSON с целым числом от 0 до 100.
#[allow(unused_variables)]
pub fn parse_score(text: &str) -> Result<Score, serde_json::Error> {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Адрес сервера (задача 5).
#[derive(Debug, PartialEq)]
pub struct Server {
    pub host: String,
    pub port: u16,
}

/// Конфигурация программы (задача 5).
#[derive(Debug, PartialEq)]
pub struct Config {
    pub server: Server,
    pub log_file: Option<String>,
}

/// Задача 5 со звёздочкой. Записывает конфигурацию в TOML.
#[allow(unused_variables)]
pub fn config_toml(config: &Config) -> Result<String, toml::ser::Error> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

/// Задача 5 со звёздочкой. Читает конфигурацию из TOML.
#[allow(unused_variables)]
pub fn parse_config(text: &str) -> Result<Config, toml::de::Error> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_01_tests.rs"]
mod tests;
