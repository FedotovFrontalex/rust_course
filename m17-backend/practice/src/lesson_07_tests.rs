//! Тесты к задачам урока 17.7: конечные точки через `oneshot`.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::routing::get;
use axum::Router;
use http_body_util::BodyExt;
use tower::ServiceExt;

use super::*;

#[tokio::test]
async fn health_always_answers_ok() {
    assert_eq!(health(), StatusCode::OK);
}

#[tokio::test]
async fn counter_grows_with_requests() {
    let state = Arc::new(Metrics::default());
    let first = count(State(Arc::clone(&state))).await;
    let second = count(State(Arc::clone(&state))).await;
    assert_eq!(first, "requests: 1");
    assert_eq!(second, "requests: 2");
    assert_eq!(state.requests.load(Ordering::Relaxed), 2);
}

#[test]
fn metric_line_is_prometheus_shaped() {
    assert_eq!(metric_line("requests", 7), "requests{service=\"demo\"} 7");
    assert_eq!(metric_line("requests", 0), "requests{service=\"demo\"} 0");
}

#[tokio::test]
async fn router_answers_health_and_metrics() {
    let metrics = Arc::new(Metrics::default());
    let app = build_router(Arc::clone(&metrics));

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .expect("запрос собран"),
        )
        .await
        .expect("ответ получен");
    assert_eq!(response.status(), StatusCode::OK);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/metrics")
                .body(Body::empty())
                .expect("запрос собран"),
        )
        .await
        .expect("ответ получен");
    let body = BodyExt::collect(response.into_body())
        .await
        .expect("тело собрано");
    assert_eq!(
        String::from_utf8_lossy(&body.to_bytes()),
        "requests{service=\"demo\"} 0"
    );
}

#[tokio::test]
async fn ready_future_finishes_immediately() {
    let app = Router::new().route("/", get(|| async { "x" }));
    let started = std::time::Instant::now();
    let result = tokio::time::timeout(
        Duration::from_secs(5),
        serve_until(app, std::future::ready(())),
    )
    .await
    .expect("сервер завершился по готовому будущему");
    assert!(result.is_ok());
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "готовое будущее завершает сервер сразу"
    );
}
