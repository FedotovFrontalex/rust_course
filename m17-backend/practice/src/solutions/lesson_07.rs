//! Эталонные решения задач урока 17.7. «Наблюдаемость».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_07`.

use std::future::Future;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::Router;

/// Счётчики приложения (задача 2).
#[derive(Debug, Default)]
pub struct Metrics {
    /// Число обработанных запросов.
    pub requests: AtomicUsize,
}

/// Задача 1. Конечная точка живости: всегда `200`.
pub async fn health() -> StatusCode {
    StatusCode::OK
}

/// Задача 2. Текст счётчика запросов.
pub async fn count(State(state): State<Arc<Metrics>>) -> String {
    let total = state.requests.fetch_add(1, Ordering::Relaxed) + 1;
    format!("requests: {total}")
}

/// Задача 3. Строка метрики Prometheus без перевода строки.
pub fn metric_line(name: &str, value: usize) -> String {
    format!("{name}{{service=\"demo\"}} {value}")
}

/// Задача 4. Маршрутизатор здоровья и метрик.
pub fn build_router(metrics: Arc<Metrics>) -> Router {
    // Формат метрик — текстовый: заголовок типа и строка без JSON-обёртки.
    async fn metrics_handler(State(state): State<Arc<Metrics>>) -> axum::response::Response {
        use axum::response::IntoResponse;

        let requests = state.requests.load(Ordering::Relaxed);
        let mut response = metric_line("requests", requests).into_response();
        response.headers_mut().insert(
            axum::http::header::CONTENT_TYPE,
            "text/plain; version=0.0.4".parse().expect("ASCII"),
        );
        response
    }

    Router::new()
        .route("/health", get(health))
        .route("/metrics", get(metrics_handler))
        .with_state(metrics)
}

/// Задача 5 со звёздочкой. Сервер, который завершается по будущему.
///
/// Порт `0` — свободный порт на `127.0.0.1`. Метод `with_graceful_shutdown`
/// документирован у `axum::serve`: сервер работает, пока не завершится
/// переданное будущее, затем дренажит текущие запросы.
pub async fn serve_until(
    app: Router,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> Result<(), std::io::Error> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown)
        .await
}

/// Запрос целиком для будущих слоёв наблюдаемости.
pub type AppRequest = Request;

#[cfg(test)]
#[path = "../lesson_07_tests.rs"]
mod tests;
