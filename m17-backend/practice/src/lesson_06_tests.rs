//! Тесты к задачам урока 17.6: слои через `oneshot`, без сети.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Instant;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::routing::get;
use axum::Router;
use http_body_util::BodyExt;
use tower::ServiceExt;

use super::*;

async fn get_response(app: Router, uri: &str, body: Body) -> (StatusCode, String) {
    let response = app
        .oneshot(
            Request::builder()
                .uri(uri)
                .body(body)
                .expect("запрос собран"),
        )
        .await
        .expect("ответ получен");
    let status = response.status();
    let text = BodyExt::collect(response.into_body())
        .await
        .expect("тело собрано");
    let text = String::from_utf8_lossy(&text.to_bytes()).into_owned();
    (status, text)
}

#[tokio::test]
async fn slow_router_takes_time() {
    let start = Instant::now();
    let (_, _) = get_response(slow_router(), "/slow", Body::empty()).await;
    assert!(start.elapsed().as_secs() >= 5, "обработчик должен спать");
}

#[tokio::test]
async fn fast_router_answers_immediately() {
    let (status, text) = get_response(fast_router(), "/", Body::empty()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(text, "быстрый ответ");
}

#[tokio::test]
async fn timeout_layer_cuts_slow_requests() {
    let app = with_timeout(slow_router());
    let start = Instant::now();
    let (status, _) = get_response(app, "/slow", Body::empty()).await;
    assert!(start.elapsed().as_secs() < 5, "слой должен оборвать раньше");
    assert!(
        status.is_client_error() || status.is_server_error(),
        "{status}"
    );
}

#[tokio::test]
async fn timeout_layer_passes_fast_requests() {
    let app = with_timeout(fast_router());
    let (status, _) = get_response(app, "/", Body::empty()).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn limit_layer_rejects_big_bodies() {
    // Предел замечает тот, кто читает тело: экстрактор String читает его целиком.
    async fn echo(body: String) -> String {
        body
    }
    let app = Router::new().route("/", get(echo));
    let app = with_limit(app);

    let big = vec![0u8; 100];
    let (status, _) = get_response(app.clone(), "/", Body::from(big)).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    let (status, text) = get_response(app, "/", Body::from("малое тело")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(text, "малое тело");
}

#[tokio::test]
async fn marker_layer_adds_the_header() {
    let app = Router::new().route("/", get(|| async { "ответ" }));
    let app = with_marker(app);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/")
                .body(Body::empty())
                .expect("запрос собран"),
        )
        .await
        .expect("ответ получен");
    assert_eq!(
        response
            .headers()
            .get("x-marker")
            .and_then(|value| value.to_str().ok()),
        Some("ok")
    );
}

#[tokio::test]
async fn counted_layer_counts_requests() {
    let counter = Arc::new(AtomicUsize::new(0));
    let app = Router::new().route("/", get(|| async { "ответ" }));
    let app = counted(app, Arc::clone(&counter));

    let _ = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/")
                .body(Body::empty())
                .expect("запрос собан"),
        )
        .await
        .expect("ответ получен");
    let _ = app
        .oneshot(
            Request::builder()
                .uri("/")
                .body(Body::empty())
                .expect("запрос собран"),
        )
        .await
        .expect("ответ получен");
    assert_eq!(counter.load(Ordering::Relaxed), 2);
}
