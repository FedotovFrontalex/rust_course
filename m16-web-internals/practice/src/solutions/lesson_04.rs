//! Эталонные решения задач урока 16.4. «Библиотеки `http` и `hyper`».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_04`.

use std::convert::Infallible;

use bytes::Bytes;
use http::header::HeaderMap;
use http::Method;
use http_body_util::{BodyExt, Full};
use hyper::{Request, Response, StatusCode};

/// Задача 1. Собирает ответ с данным статусом и телом.
pub fn response_of(status: StatusCode, text: &str) -> Response<Full<Bytes>> {
    let mut response = Response::new(Full::from(String::from(text)));
    *response.status_mut() = status;
    response
}

/// Задача 2. Подбирает статус для маршрутов урока.
pub fn decide(method: &Method, path: &str) -> StatusCode {
    match (method, path) {
        (&Method::GET, "/") | (&Method::POST, "/echo") => StatusCode::OK,
        (_, "/echo") => StatusCode::METHOD_NOT_ALLOWED,
        _ => StatusCode::NOT_FOUND,
    }
}

/// Задача 3. Длина тела по заголовку `Content-Length`.
pub fn content_length(headers: &HeaderMap) -> Option<usize> {
    let value = headers.get("content-length")?;
    value.to_str().ok()?.parse::<usize>().ok()
}

/// Задача 4. Эхо: ответ с текстом «получено {text}».
pub fn echo(text: &str) -> Response<Full<Bytes>> {
    Response::new(Full::from(format!("получено {text}")))
}

/// Задача 5 со звёздочкой. Служба маршрутов на телах в памяти.
pub async fn greet(req: Request<Full<Bytes>>) -> Result<Response<Full<Bytes>>, Infallible> {
    let method = req.method().clone();
    let path = req.uri().path().to_string();
    match (method, path.as_str()) {
        (Method::GET, "/") => Ok(response_of(StatusCode::OK, "это главная страница")),
        (Method::POST, "/echo") => {
            let collected = BodyExt::collect(req.into_body())
                .await
                .expect("тело уже в памяти");
            let bytes = collected.to_bytes();
            let text = String::from_utf8_lossy(&bytes);
            Ok(echo(&text))
        }
        _ => Ok(response_of(StatusCode::NOT_FOUND, "такого пути нет")),
    }
}

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;
