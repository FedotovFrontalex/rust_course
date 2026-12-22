//! Тесты к задачам урока 17.1.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{Request, StatusCode};
use axum::Json;
use http_body_util::BodyExt;
use tower::ServiceExt;

use super::*;

#[tokio::test]
async fn greet_names_the_person() {
    let answer = greet(Path(String::from("anna"))).await;
    assert_eq!(answer, "привет, anna!");
}

#[tokio::test]
async fn visits_counts_every_call() {
    let state = Arc::new(Counter::default());
    let first = visits(State(Arc::clone(&state))).await;
    let second = visits(State(Arc::clone(&state))).await;
    assert_eq!(first, "визитов: 1");
    assert_eq!(second, "визитов: 2");
    assert_eq!(state.total.load(Ordering::Relaxed), 2);
}

#[tokio::test]
async fn echo_returns_the_same_value() {
    let payload = Echo {
        text: String::from("заметка"),
    };
    let answer = echo(Json(Echo {
        text: String::from("заметка"),
    }))
    .await;
    assert_eq!(answer.0.text, payload.text);
}

#[tokio::test]
async fn router_answers_the_routes() {
    let app = build_router(Arc::new(Counter::default()));

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/hello/oleg")
                .body(Body::empty())
                .expect("запрос собран"),
        )
        .await
        .expect("ответ получен");
    assert_eq!(response.status(), StatusCode::OK);
    let body = BodyExt::collect(response.into_body())
        .await
        .expect("тело собрано");
    assert_eq!(String::from_utf8_lossy(&body.to_bytes()), "привет, oleg!");

    let response = app
        .oneshot(
            Request::builder()
                .uri("/нет")
                .body(Body::empty())
                .expect("запрос собран"),
        )
        .await
        .expect("ответ получен");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn divide_divides_or_rejects() {
    assert_eq!(divide(Path((20, 4))).await, Ok(String::from("5")));
    let error = divide(Path((20, 0))).await.expect_err("ноль запрещён");
    assert_eq!(error.0, StatusCode::BAD_REQUEST);
    assert_eq!(error.1, "делить на ноль нельзя");
}
