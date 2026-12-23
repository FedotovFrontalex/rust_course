//! Эталонные решения задач урока 17.6. «Промежуточное ПО в Axum».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_06`.

use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::Request;
use axum::http::StatusCode;
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::get;
use axum::Router;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::timeout::TimeoutLayer;

/// Задача 1. Маршрутизатор с медленным обработчиком.
pub fn slow_router() -> Router {
    async fn slow() -> &'static str {
        tokio::time::sleep(Duration::from_secs(5)).await;
        "дошёл"
    }
    Router::new().route("/slow", get(slow))
}

/// Задача 1. Маршрутизатор с мгновенным ответом.
pub fn fast_router() -> Router {
    async fn index() -> &'static str {
        "быстрый ответ"
    }
    Router::new().route("/", get(index))
}

/// Задача 2. Надевает слой таймаута на сто миллисекунд.
pub fn with_timeout(app: Router) -> Router {
    app.layer(TimeoutLayer::with_status_code(
        StatusCode::REQUEST_TIMEOUT,
        Duration::from_millis(100),
    ))
}

/// Задача 3. Надевает слой предела тела на 64 байта.
pub fn with_limit(app: Router) -> Router {
    app.layer(RequestBodyLimitLayer::new(64))
}

/// Задача 4. Надевает слой-функцию с заголовком `x-marker: ok`.
pub fn with_marker(app: Router) -> Router {
    async fn add_marker(request: Request, next: Next) -> Response {
        let mut response = next.run(request).await;
        response
            .headers_mut()
            .insert("x-marker", "ok".parse().expect("ASCII"));
        response
    }
    app.layer(middleware::from_fn(add_marker))
}

/// Задача 5 со звёздочкой. Надевает слой-счётчик с общим состоянием.
pub fn counted(app: Router, counter: Arc<AtomicUsize>) -> Router {
    async fn count(counter: Arc<AtomicUsize>, request: Request, next: Next) -> Response {
        counter.fetch_add(1, Ordering::Relaxed);
        next.run(request).await
    }
    app.layer(middleware::from_fn(move |request: Request, next: Next| {
        let counter = Arc::clone(&counter);
        async move { count(counter, request, next).await }
    }))
}

#[cfg(test)]
#[path = "../lesson_06_tests.rs"]
mod tests;
