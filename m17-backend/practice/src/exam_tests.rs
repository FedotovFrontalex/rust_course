//! Тесты к практическим задачам экзамена Модуля 17.

use std::sync::Arc;
use std::sync::Mutex;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;

use super::*;

#[test]
fn note_error_maps_to_statuses() {
    let missing = NoteError::NotFound(7).into_response();
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
    let empty = NoteError::Empty.into_response();
    assert_eq!(empty.status(), StatusCode::BAD_REQUEST);
}

#[test]
fn memory_store_creates_and_lists() {
    let store = MemoryNotes::default();
    let note = store.create(String::from("первая")).expect("создано");
    assert_eq!(note.id, 1);
    assert_eq!(note.text, "первая");
    let second = store.create(String::from("вторая")).expect("создано");
    assert_eq!(second.id, 2);

    let list = store.list();
    assert_eq!(list, [note, second]);
}

#[test]
fn memory_store_rejects_empty_and_missing() {
    let store = MemoryNotes::default();
    assert_eq!(store.create(String::from("  ")), Err(NoteError::Empty));
    assert_eq!(store.delete(99), Err(NoteError::NotFound(99)));
}

#[tokio::test]
async fn add_header_layer_sets_the_header() {
    let app = axum::Router::new()
        .route("/", axum::routing::get(|| async { "ответ" }))
        .layer(axum::middleware::from_fn(add_header));
    let response = app
        .oneshot(
            Request::builder()
                .uri("/")
                .body(Body::empty())
                .expect("запрос собан"),
        )
        .await
        .expect("ответ получен");
    assert_eq!(
        response
            .headers()
            .get("x-served-by")
            .and_then(|value| value.to_str().ok()),
        Some("экзамен")
    );
}

#[tokio::test]
async fn router_answers_crud() {
    let app = build_router(Arc::new(MemoryNotes::default()));

    // Создание
    let body = serde_json::to_string(&serde_json::json!({"text": "первая"}))
        .expect("JSON собан");
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/notes")
                .header("content-type", "application/json")
                .body(Body::from(body))
                .expect("запрос собан"),
        )
        .await
        .expect("ответ получен");
    assert_eq!(response.status(), StatusCode::CREATED);
    let body = BodyExt::collect(response.into_body())
        .await
        .expect("тело собрано");
    let note: Note = serde_json::from_slice(&body.to_bytes()).expect("JSON разобан");
    assert_eq!(note.id, 1);

    // Просмотр
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/notes/{}", note.id))
                .body(Body::empty())
                .expect("запрос собан"),
        )
        .await
        .expect("ответ получен");
    assert_eq!(response.status(), StatusCode::OK);

    // Удаление
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/notes/{}", note.id))
                .body(Body::empty())
                .expect("запрос собан"),
        )
        .await
        .expect("ответ получен");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    // Отсутствие после удаления
    let response = app
        .oneshot(
            Request::builder()
                .uri(format!("/notes/{}", note.id))
                .body(Body::empty())
                .expect("запрос собан"),
        )
        .await
        .expect("ответ получен");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
