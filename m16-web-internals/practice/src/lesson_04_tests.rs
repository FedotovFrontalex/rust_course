//! Тесты к задачам урока 16.4.

use bytes::Bytes;
use http::header::{HeaderMap, HeaderValue};
use http::Method;
use http_body_util::{BodyExt, Full};
use hyper::{Request, StatusCode};

use super::*;

#[test]
fn response_carries_status_and_body() {
    let reply = response_of(StatusCode::OK, "привет");
    assert_eq!(reply.status(), StatusCode::OK);
    let body = reply.into_body().into_inner().expect("тело не тронуто");
    assert_eq!(body, Bytes::from("привет"));
}

#[test]
fn response_carries_the_reason_phrase() {
    let reply = response_of(StatusCode::NOT_FOUND, "нет");
    assert_eq!(reply.status(), StatusCode::NOT_FOUND);
    assert_eq!(reply.status().canonical_reason(), Some("Not Found"));
}

#[test]
fn decide_matches_the_lesson_table() {
    assert_eq!(decide(&Method::GET, "/"), StatusCode::OK);
    assert_eq!(decide(&Method::POST, "/echo"), StatusCode::OK);
    assert_eq!(
        decide(&Method::DELETE, "/echo"),
        StatusCode::METHOD_NOT_ALLOWED
    );
    assert_eq!(decide(&Method::GET, "/нет"), StatusCode::NOT_FOUND);
}

#[test]
fn content_length_reads_the_header() {
    let mut headers = HeaderMap::new();
    headers.insert("Content-Length", HeaderValue::from_static("25"));
    assert_eq!(content_length(&headers), Some(25));

    let mut lowercase = HeaderMap::new();
    lowercase.insert("content-length", HeaderValue::from_static("7"));
    assert_eq!(content_length(&lowercase), Some(7));
}

#[test]
fn content_length_hides_broken_values() {
    let mut garbage = HeaderMap::new();
    garbage.insert(
        "Content-Length",
        HeaderValue::from_bytes("много".as_bytes()).expect("байты корректны"),
    );
    assert_eq!(content_length(&garbage), None);
    let empty = HeaderMap::new();
    assert_eq!(content_length(&empty), None);
}

#[test]
fn echo_answers_with_the_text() {
    let reply = echo("заметка");
    assert_eq!(reply.status(), StatusCode::OK);
    let body = reply.into_body().into_inner().expect("тело не тронуто");
    assert_eq!(body, Bytes::from("получено заметка"));
}

#[tokio::test]
async fn greet_routes_the_home_page() {
    let request = Request::builder()
        .method(Method::GET)
        .uri("/")
        .body(Full::new(Bytes::new()))
        .expect("запрос собран");
    let response = greet(request).await.expect("ошибки не бывает");
    assert_eq!(response.status(), StatusCode::OK);
    let collected = BodyExt::collect(response.into_body())
        .await
        .expect("тело собрано");
    assert_eq!(collected.to_bytes(), Bytes::from("это главная страница"));
}

#[tokio::test]
async fn greet_echoes_the_body() {
    let request = Request::builder()
        .method(Method::POST)
        .uri("/echo")
        .body(Full::new(Bytes::from("заметка")))
        .expect("запрос собран");
    let response = greet(request).await.expect("ошибки не бывает");
    let collected = BodyExt::collect(response.into_body())
        .await
        .expect("тело собрано");
    assert_eq!(collected.to_bytes(), Bytes::from("получено заметка"));
}

#[tokio::test]
async fn greet_answers_404_for_unknown_paths() {
    let request = Request::builder()
        .method(Method::GET)
        .uri("/нет")
        .body(Full::new(Bytes::new()))
        .expect("запрос собран");
    let response = greet(request).await.expect("ошибки не бывает");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
