//! Эталонные решения задач урока 17.1. «Axum».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_01`.

use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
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
pub async fn greet(Path(name): Path<String>) -> String {
    format!("привет, {name}!")
}

/// Задача 2. Число посещений с нарастающим счётчиком.
pub async fn visits(State(state): State<Arc<Counter>>) -> String {
    let total = state.total.fetch_add(1, Ordering::Relaxed) + 1;
    format!("визитов: {total}")
}

/// Задача 3. Эхо: то же значение в ответе.
pub async fn echo(Json(payload): Json<Echo>) -> Json<Echo> {
    Json(payload)
}

/// Задача 5 со звёздочкой. Частное или отказ с кодом 400.
pub async fn divide(
    Path(numbers): Path<(u32, u32)>,
) -> Result<String, (axum::http::StatusCode, String)> {
    let (a, b) = numbers;
    match a.checked_div(b) {
        Some(result) => Ok(result.to_string()),
        None => Err((
            axum::http::StatusCode::BAD_REQUEST,
            String::from("делить на ноль нельзя"),
        )),
    }
}

/// Задача 4. Маршрутизатор: главная, приветствие и счётчик.
pub fn build_router(state: Arc<Counter>) -> Router {
    async fn index() -> &'static str {
        "это сервис"
    }

    Router::new()
        .route("/", get(index))
        .route("/hello/{name}", get(greet))
        .route("/visits", get(visits))
        .with_state(state)
}

#[cfg(test)]
#[path = "../lesson_01_tests.rs"]
mod tests;
