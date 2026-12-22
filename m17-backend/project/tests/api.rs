//! Интеграционные тесты REST API: CRUD через `oneshot`, без сети.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;

use tasks_api::MemoryStore;
use tasks_api::TaskStore;

fn app() -> axum::Router {
    tasks_api::build_router(Arc::new(MemoryStore::default()))
}

async fn post_task(app: &axum::Router, title: &str) -> (StatusCode, Task) {
    let body = serde_json::to_string(&NewTask {
        title: String::from(title),
    })
    .expect("JSON собран");
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/tasks")
                .header("content-type", "application/json")
                .body(Body::from(body))
                .expect("запрос собан"),
        )
        .await
        .expect("ответ получен");
    let status = response.status();
    let body = BodyExt::collect(response.into_body())
        .await
        .expect("тело собрано");
    let task: Task = serde_json::from_slice(&body.to_bytes()).expect("JSON разобран");
    (status, task)
}

#[tokio::test]
async fn create_returns_201_and_the_task() {
    let app = app();
    let (status, task) = post_task(&app, "выучить axum").await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(task.title, "выучить axum");
    assert!(!task.done);
}

#[tokio::test]
async fn create_rejects_empty_title() {
    let app = app();
    let (status, task) = post_task(&app, "  ").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(task.title, "");
}

#[tokio::test]
async fn list_returns_tasks_in_order() {
    let app = app();
    let (_, first) = post_task(&app, "первая").await;
    let (_, second) = post_task(&app, "вторая").await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/tasks")
                .body(Body::empty())
                .expect("запрос собан"),
        )
        .await
        .expect("ответ получен");
    let body = BodyExt::collect(response.into_body())
        .await
        .expect("тело собрано");
    let tasks: Vec<Task> = serde_json::from_slice(&body.to_bytes()).expect("JSON разобан");
    assert_eq!(tasks, [first, second]);
}

#[tokio::test]
async fn show_returns_404_for_missing_id() {
    let app = app();
    let response = app
        .oneshot(
            Request::builder()
                .uri("/tasks/99")
                .body(Body::empty())
                .expect("запрос собан"),
        )
        .await
        .expect("ответ получен");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn mark_done_and_delete() {
    let app = app();
    let (_, task) = post_task(&app, "выполнить меня").await;

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PATCH")
                .uri(format!("/tasks/{}", task.id))
                .body(Body::empty())
                .expect("запрос собан"),
        )
        .await
        .expect("ответ получен");
    assert_eq!(response.status(), StatusCode::OK);
    let body = BodyExt::collect(response.into_body())
        .await
        .expect("тело собрано");
    let done_task: Task = serde_json::from_slice(&body.to_bytes()).expect("JSON разобан");
    assert!(done_task.done);

    let response = app
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/tasks/{}", task.id))
                .body(Body::empty())
                .expect("запрос собан"),
        )
        .await
        .expect("ответ получен");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let response = app
        .oneshot(
            Request::builder()
                .uri(format!("/tasks/{}", task.id))
                .body(Body::empty())
                .expect("запрос собан"),
        )
        .await
        .expect("ответ получен");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn task_error_maps_to_status() {
    let error = TaskError::NotFound(5);
    let response = axum::response::IntoResponse::into_response(error);
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let error = TaskError::Empty;
    let response = axum::response::IntoResponse::into_response(error);
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

/// Импорт `NewTask` для полноты.
#[allow(unused)]
fn ensure_exports() {
    let _ = std::marker::PhantomData::<NewTask>;
}
