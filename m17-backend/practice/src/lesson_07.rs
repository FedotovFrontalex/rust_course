//! Задачи урока 17.7. «Наблюдаемость».
//!
//! Проверка из папки `practice`: `cargo test lesson_07`.
//!
//! Здоровье, счётчики, строка метрики и маршрутизатор — через `oneshot`,
//! без сети. Задача 5 — со звёздочкой.

use std::future::Future;
use std::sync::atomic::AtomicUsize;
use std::sync::Arc;

use axum::extract::{Request, State};
use axum::Router;

/// Счётчики приложения (задача 2).
#[derive(Debug, Default)]
pub struct Metrics {
    /// Число обработанных запросов.
    pub requests: AtomicUsize,
}

/// Задача 1. Конечная точка живости: всегда `200`.
#[allow(unused_variables)]
pub async fn health() -> axum::http::StatusCode {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Текст счётчика запросов.
#[allow(unused_variables)]
pub async fn count(State(state): State<Arc<Metrics>>) -> String {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Строка метрики Prometheus без перевода строки.
#[allow(unused_variables)]
pub fn metric_line(name: &str, value: usize) -> String {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Маршрутизатор здоровья и метрик.
#[allow(unused_variables)]
pub fn build_router(metrics: Arc<Metrics>) -> Router {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Сервер, который завершается по будущему.
#[allow(unused_variables)]
pub async fn serve_until(
    app: Router,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> Result<(), std::io::Error> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

/// Запрос целиком для будущих слоёв наблюдаемости.
pub type AppRequest = Request;

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_07_tests.rs"]
mod tests;
