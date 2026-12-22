//! Эталонные решения практических задач экзамена Модуля 16.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.

use std::convert::Infallible;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

use bytes::Bytes;
use http_body_util::BodyExt;
use http_body_util::Full;
use hyper::{Request, Response, StatusCode};
use tower_service::Service;

/// Тело в `Box` для задач экзамена.
pub type BoxBody = http_body_util::combinators::BoxBody<Bytes, Infallible>;

/// Задача 1. Служба, отвечающая текстом запроса заглавными буквами.
#[derive(Debug, Default)]
pub struct Upper;

impl Service<Request<Full<Bytes>>> for Upper {
    type Response = Response<BoxBody>;
    type Error = Infallible;
    type Future = Pin<Box<dyn Future<Output = Result<Response<BoxBody>, Infallible>> + Send>>;

    fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<Result<(), Infallible>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, req: Request<Full<Bytes>>) -> Self::Future {
        Box::pin(async move {
            let collected = BodyExt::collect(req.into_body())
                .await
                .expect("тело уже в памяти");
            let text = String::from_utf8_lossy(&collected.to_bytes()).to_uppercase();
            let mut response = Response::new(Full::from(text).boxed());
            *response.status_mut() = StatusCode::OK;
            Ok(response)
        })
    }
}

/// Почему дочитывание остановилось с превышением (задача 2).
#[derive(Debug, PartialEq)]
pub enum DrainError {
    /// Суммарный объём превысил предел.
    TooBig,
}

/// Задача 2. Дочитывание до `WouldBlock` с пределом суммарных байт.
pub fn drain_limited(
    buffer: &mut Vec<u8>,
    reads: &[std::io::Result<&[u8]>],
    max: usize,
) -> Result<usize, DrainError> {
    let mut total = 0;
    for read in reads {
        match read {
            Ok(chunk) => {
                if total + chunk.len() > max {
                    return Err(DrainError::TooBig);
                }
                buffer.extend_from_slice(chunk);
                total += chunk.len();
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                return Ok(total);
            }
            Err(error) => {
                return Err(DrainError::TooBig);
            }
        }
    }
    Ok(total)
}

/// Задача 3. Совпадение шаблона со звёздочкой: `*` съедает любое число кусков.
pub fn matches_wildcard(pattern: &str, path: &str) -> bool {
    let mut pattern: Vec<&str> = pattern.split('/').collect();
    let path: Vec<&str> = path.split('/').collect();
    for (index, part) in pattern.iter().enumerate() {
        if *part == "*" {
            let tail = pattern.len() - index - 1;
            if path.len() < index + tail {
                return false;
            }
            let rest_pattern = &pattern[index + 1..];
            let rest_path = &path[path.len() - tail..];
            return rest_pattern
                .iter()
                .zip(rest_path)
                .all(|(part, real)| part.starts_with(':') || part == real);
        }
        match path.get(index) {
            Some(real) if (part.starts_with(':') || part == real) => continue,
            _ => return false,
        }
    }
    pattern.len() == path.len()
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
