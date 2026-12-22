//! Задачи урока 16.4. «Библиотеки `http` и `hyper`».
//!
//! Проверка из папки `practice`: `cargo test lesson_04`.
//!
//! Типы сообщений, заголовки и службы без сети: тесты пятой задачи работают
//! на Tokio, но сокеты не открывают. Задача 5 — со звёздочкой.

use std::convert::Infallible;

use bytes::Bytes;
use http::header::HeaderMap;
use http::Method;
use http_body_util::Full;
use hyper::{Request, Response, StatusCode};

/// Задача 1. Собирает ответ с данным статусом и телом.
#[allow(unused_variables)]
pub fn response_of(status: StatusCode, text: &str) -> Response<Full<Bytes>> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Подбирает статус для маршрутов урока.
#[allow(unused_variables)]
pub fn decide(method: &Method, path: &str) -> StatusCode {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Длина тела по заголовку `Content-Length`.
#[allow(unused_variables)]
pub fn content_length(headers: &HeaderMap) -> Option<usize> {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Эхо: ответ с текстом «получено {text}».
#[allow(unused_variables)]
pub fn echo(text: &str) -> Response<Full<Bytes>> {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Служба маршрутов на телах в памяти.
#[allow(unused_variables)]
pub async fn greet(req: Request<Full<Bytes>>) -> Result<Response<Full<Bytes>>, Infallible> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_04_tests.rs"]
mod tests;
