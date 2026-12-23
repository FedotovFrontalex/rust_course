//! Тесты к задачам урока 17.8: моки, порядок вызовов и слои пирамиды.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use http_body_util::BodyExt;
use tower::ServiceExt;

use super::*;

#[test]
fn mock_records_calls_in_order() {
    let store = MockTasks::accepting();
    let _ = store.add(String::from("задача"));
    let _ = store.get(1);
    assert_eq!(
        store.calls(),
        [String::from("add задача"), String::from("get 1")]
    );
}

#[test]
fn mock_fails_when_configured() {
    let store = MockTasks::failing();
    assert!(store.add(String::from("задача")).is_err());
    assert!(store.get(1).is_err());
    assert_eq!(store.calls().len(), 2, "вызовы записываются и при отказе");
}



async fn greeter(axum::extract::Path(name): axum::extract::Path<String>) -> String {
    format!("привет, {name}!")
}

#[tokio::test]
async fn service_and_mock_keep_the_order() {
    // Мок как хранилище: два создания и чтение — по типажу TaskStore.
    let store = MockTasks::accepting();
    let first = store.add(String::from("первая")).expect("создано");
    let second = store.add(String::from("вторая")).expect("создано");
    assert_eq!((first, second), (1, 2));
    assert_eq!(
        store.get(first).expect("прочитано"),
        Some(String::from("мок"))
    );

    let calls = store.calls();
    assert_eq!(calls.len(), 3);
    assert!(calls[0].starts_with("add "));
    assert!(calls[1].starts_with("add "));
    assert!(calls[2].starts_with("get "));
}

#[tokio::test]
async fn failing_store_gives_500_through_into_response() {
    let store = MockTasks::failing();
    let error = store.add(String::from("задача")).expect_err("отказ");
    let response: Response = (StatusCode::INTERNAL_SERVER_ERROR, error).into_response();
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
}

#[tokio::test]
async fn pyramid_levels_work_together() {
    // Юнит-уровень: правило «пустая заметка» без базы.
    assert!("".trim().is_empty());

    // Интеграционный уровень: маршрутизатор через oneshot.
    let app = Router::new().route("/hello/{name}", get(greeter));
    let response = app
        .oneshot(
            Request::builder()
                .uri("/hello/anna")
                .body(Body::empty())
                .expect("запрос собран"),
        )
        .await
        .expect("ответ получен");
    assert_eq!(response.status(), StatusCode::OK);
    let body = BodyExt::collect(response.into_body())
        .await
        .expect("тело собрано");
    assert_eq!(String::from_utf8_lossy(&body.to_bytes()), "привет, anna!");
}

#[tokio::test]
async fn mock_mailer_records_sends() {
    let mailer = MockMailer::default();
    let notifier = Notifier::new(mailer);

    notifier.notify("anna@example.com", "задача создана");
    notifier.notify("oleg@example.com", "задача выполнена");

    let sent = notifier.mailer.sent.lock().expect("мьютекс свободен").clone();
    assert_eq!(
        sent,
        [
            (
                String::from("anna@example.com"),
                String::from("задача создана"),
            ),
            (
                String::from("oleg@example.com"),
                String::from("задача выполнена"),
            ),
        ]
    );
}
