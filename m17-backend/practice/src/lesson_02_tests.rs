//! Тесты к задачам урока 17.2.

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;

use super::*;

#[test]
fn memory_store_roundtrip() {
    let store = MemoryNotes::default();
    let first = store.add(String::from("первая")).expect("заметка сохранена");
    let second = store.add(String::from("вторая")).expect("заметка сохранена");
    assert_eq!((first, second), (1, 2));
    assert_eq!(
        store.get(first).expect("хранилище живо"),
        Some(String::from("первая"))
    );
    assert_eq!(store.get(99).expect("хранилище живо"), None);
}

#[test]
fn service_applies_the_rules() {
    let service = NoteService::new(MemoryNotes::default());
    assert_eq!(service.create(String::from("текст")), Ok(1));
    assert_eq!(service.create(String::from("")), Err(NoteError::Empty));
    assert_eq!(service.get(1), Ok(String::from("текст")));
    assert_eq!(service.get(9), Err(NoteError::NotFound(9)));
}

#[test]
fn note_errors_become_statuses() {
    let empty = NoteError::Empty.into_response();
    assert_eq!(empty.status(), StatusCode::BAD_REQUEST);
    let missing = NoteError::NotFound(9).into_response();
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn show_uses_the_service() {
    let service = Arc::new(NoteService::new(MemoryNotes::default()));
    service.create(String::from("текст")).expect("заметка создана");

    let answer = show(
        axum::extract::State(Arc::clone(&service)),
        axum::extract::Path(1),
    )
    .await;
    assert_eq!(answer, Ok(String::from("текст")));

    let error = show(axum::extract::State(service), axum::extract::Path(9))
        .await
        .expect_err("нет такой");
    assert_eq!(error, NoteError::NotFound(9));
    assert_eq!(error.into_response().status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn broken_store_is_storage_error_with_500() {
    let service = NoteService::new(BrokenStore);
    let error = service
        .create(String::from("текст"))
        .expect_err("хранилище сломано");
    assert_eq!(error, NoteError::Storage(StorageError::Down));
    assert_eq!(
        error.into_response().status(),
        StatusCode::INTERNAL_SERVER_ERROR
    );
}
