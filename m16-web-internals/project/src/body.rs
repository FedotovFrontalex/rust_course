//! Тела ответов: один тип для всего приложения.

use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::{Response, StatusCode};

/// Тело-коробка: поток и память сводятся к одному типу.
pub type BoxBody = http_body_util::combinators::BoxBody<Bytes, Infallible>;

/// Ошибки обработчиков: их не бывает — сбои превращаются в ответы.
pub type Infallible = std::convert::Infallible;

/// Ответ с текстом и данным статусом.
pub fn text_response(status: StatusCode, text: &str) -> Response<BoxBody> {
    let mut response = Response::new(Full::from(String::from(text)).boxed());
    *response.status_mut() = status;
    response
}
