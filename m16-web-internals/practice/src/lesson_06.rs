//! Задачи урока 16.6. «Собственный мини-фреймворк».
//!
//! Проверка из папки `practice`: `cargo test lesson_06`.
//!
//! Маршрутизация без сети: совпадение шаблонов, параметры пути, ошибки
//! обработчика и решения маршрутизатора. Задача 5 — со звёздочкой.

use http::Method;
use hyper::StatusCode;

/// Задача 1. Совпадают ли шаблон и путь по кускам.
#[allow(unused_variables)]
pub fn matches(pattern: &str, path: &str) -> bool {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Параметры пути парами «имя, значение».
#[allow(unused_variables)]
pub fn extract_params(pattern: &str, path: &str) -> Option<Vec<(String, String)>> {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Ошибки деления (задача 3).
#[derive(Debug, PartialEq)]
pub enum DivideError {
    /// Делитель равен нулю.
    DivideByZero,
    /// Результат не помещается в тип.
    TooLarge,
}

/// Задача 3. Деление с проверкой.
#[allow(unused_variables)]
pub fn divide(a: u32, b: u32) -> Result<u32, DivideError> {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 3. Код состояния для ошибки обработчика.
#[allow(unused_variables)]
pub fn status_for(error: &DivideError) -> StatusCode {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Маршрут без обработчика (задача 4).
#[derive(Debug)]
pub struct Route {
    /// Разрешённый метод.
    pub method: Method,
    /// Шаблон пути.
    pub pattern: String,
}

/// Решение маршрутизатора (задача 4).
#[derive(Debug, PartialEq)]
pub enum Decision {
    /// Найден маршрут по индексу.
    Handle(usize),
    /// Путь есть, метод чужой.
    WrongMethod,
    /// Пути нет.
    NotFound,
}

/// Задача 4. Решение маршрутизатора без обработчиков.
#[allow(unused_variables)]
pub fn decide(routes: &[Route], method: &Method, path: &str) -> Decision {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Результат диспетчера с параметрами (задача 5).
#[derive(Debug, PartialEq)]
pub enum Dispatch {
    /// Маршрут найден; параметры пути при нём.
    Handle(Vec<(String, String)>),
    /// Путь есть, метод чужой.
    WrongMethod,
    /// Пути нет.
    NoRoute,
}

/// Задача 5 со звёздочкой. Диспетчер с параметрами пути.
#[allow(unused_variables)]
pub fn dispatch(routes: &[Route], method: &Method, path: &str) -> Dispatch {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_06_tests.rs"]
mod tests;
