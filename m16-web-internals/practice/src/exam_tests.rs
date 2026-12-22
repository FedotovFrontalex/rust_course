//! Тесты к практическим задачам экзамена Модуля 16.

use std::task::{Context, Poll};

use bytes::Bytes;
use http::Method;
use http_body_util::BodyExt;
use http_body_util::Full;
use hyper::{Request, StatusCode};
use tower_service::Service;

use super::*;

/// Заглушка рантайма: служба задачи 1 всегда готова.
fn assert_ready(service: &mut Upper) {
    let waker = noop_waker();
    let mut cx = Context::from_waker(&waker);
    assert!(matches!(service.poll_ready(&mut cx), Poll::Ready(Ok(()))));
}

fn noop_waker() -> std::task::Waker {
    use std::task::Wake;
    struct Noop;
    impl Wake for Noop {
        fn wake(self: std::sync::Arc<Self>) {}
    }
    std::sync::Arc::new(Noop).into()
}

fn text_request(body: &str) -> Request<Full<Bytes>> {
    Request::builder()
        .method(Method::POST)
        .uri("/")
        .body(Full::new(Bytes::from(String::from(body))))
        .expect("запрос собран")
}

/// Читает тело ответа целиком как текст.
async fn body_text(body: BoxBody) -> String {
    let collected = BodyExt::collect(body).await.expect("тело собрано");
    String::from_utf8_lossy(&collected.to_bytes()).into_owned()
}

#[tokio::test]
async fn upper_answers_with_uppercase_text() {
    let mut service = Upper;
    assert_ready(&mut service);
    let response = service.call(text_request("привет")).await.expect("нет ошибки");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_text(response.into_body()).await, "ПРИВЕТ");
}

#[tokio::test]
async fn upper_preserves_bytes_and_answers_twice() {
    let mut service = Upper;
    let first = service.call(text_request("abc XYZ")).await.expect("нет ошибки");
    assert_eq!(body_text(first.into_body()).await, "ABC XYZ");
    let second = service.call(text_request("мёд")).await.expect("нет ошибки");
    assert_eq!(body_text(second.into_body()).await, "МЁД");
}

#[test]
fn drain_limited_stops_at_would_block() {
    let reads = [
        Ok("при".as_bytes()),
        Ok("вет".as_bytes()),
        Err(std::io::Error::new(std::io::ErrorKind::WouldBlock, String::from("пора"))),
    ];
    let mut buffer = Vec::new();
    assert_eq!(drain_limited(&mut buffer, &reads, 100), Ok(12));
    assert_eq!(buffer, "привет".as_bytes());
}

#[test]
fn drain_limited_reports_the_overflow() {
    let reads = [
        Ok("12345".as_bytes()),
        Ok("67890".as_bytes()),
        Ok("!!".as_bytes()),
    ];
    let mut buffer = Vec::new();
    assert_eq!(
        drain_limited(&mut buffer, &reads, 10),
        Err(DrainError::TooBig)
    );
    assert_eq!(buffer.len(), 10);
}

#[test]
fn drain_limited_treats_real_errors_and_empty_input() {
    let broken = [
        Ok("часть".as_bytes()),
        Err(std::io::Error::new(std::io::ErrorKind::ConnectionReset, String::from("уход"))),
    ];
    let mut buffer = Vec::new();
    assert!(drain_limited(&mut buffer, &broken, 100).is_err());
    let empty: [std::io::Result<&[u8]>; 0] = [];
    assert_eq!(drain_limited(&mut buffer, &empty, 100), Ok(0));
}

#[test]
fn wildcard_matches_any_tail() {
    assert!(matches_wildcard("/files/*", "/files"));
    assert!(matches_wildcard("/files/*", "/files/a"));
    assert!(matches_wildcard("/files/*", "/files/a/b/c"));
    assert!(matches_wildcard("*", "/что/угодно/здесь"));
}

#[test]
fn wildcard_keeps_fixed_pieces() {
    assert!(matches_wildcard("/api/*/status", "/api/v2/status"));
    assert!(matches_wildcard("/api/*/status", "/api/v2/inner/status"));
    assert!(!matches_wildcard("/api/*/status", "/api/v2/inner/final"));
    assert!(!matches_wildcard("/files/*", "/docs/a"));
    assert!(!matches_wildcard("/files/*/inner/*", "/files/a/other/b"));
}
