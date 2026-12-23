//! Задачи урока 17.1. «Axum».
//!
//! Проверка из папки `practice`: `cargo test lesson_01`.
//!
//! Обработчики вызываются напрямую, маршрутизаторы — методом `oneshot`;
//! сеть не открывается. Задача 5 — со звёздочкой.

use std::sync::atomic::AtomicUsize;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use serde::{Deserialize, Serialize};

/// Счётчик посещений (задача 2).
#[derive(Debug, Default)]
pub struct Counter {
    /// Сколько всего было вызовов.
    pub total: AtomicUsize,
}

/// Значение эха (задача 3).
#[derive(Debug, PartialEq, Deserialize, Serialize)]
pub struct Echo {
    /// Текст, который возвращается в ответе.
    pub text: String,
}

/// Задача 1. Приветствие по имени.
#[allow(unused_variables)]
pub async fn greet(Path(name): Path<String>) -> String {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Число посещений с нарастающим счётчиком.
#[allow(unused_variables)]
pub async fn visits(State(state): State<Arc<Counter>>) -> String {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Эхо: то же значение в ответе.
#[allow(unused_variables)]
pub async fn echo(Json(payload): Json<Echo>) -> Json<Echo> {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 5 со звёздочкой. Частное или отказ с кодом 400.
#[allow(unused_variables)]
pub async fn divide(
    Path(numbers): Path<(u32, u32)>,
) -> Result<String, (axum::http::StatusCode, String)> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

/// Задача 4. Маршрутизатор: главная, приветствие и счётчик.
#[allow(unused_variables)]
pub fn build_router(state: Arc<Counter>) -> axum::Router {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_01_tests.rs"]
mod tests;
