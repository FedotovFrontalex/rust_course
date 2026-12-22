//! Практические задачи экзамена Модуля 16.
//!
//! Проверка из папки `practice`: `cargo test exam`.
//!
//! Служба над типами `hyper`, дочитывание с пределом и шаблон со звёздочкой.
//! Сеть не открывается: тело запроса — в памяти. Эталонные решения:
//! `cargo test --features solutions exam`.

use std::convert::Infallible;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

use bytes::Bytes;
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
        // TODO: решите задачу 1
        todo!("решите задачу 1")
    }

    fn call(&mut self, req: Request<Full<Bytes>>) -> Self::Future {
        // TODO: решите задачу 1
        todo!("решите задачу 1")
    }
}

/// Почему дочитывание остановилось с превышением (задача 2).
#[derive(Debug, PartialEq)]
pub enum DrainError {
    /// Суммарный объём превысил предел.
    TooBig,
}

/// Задача 2. Дочитывание до `WouldBlock` с пределом суммарных байт.
#[allow(unused_variables)]
pub fn drain_limited(
    buffer: &mut Vec<u8>,
    reads: &[std::io::Result<&[u8]>],
    max: usize,
) -> Result<usize, DrainError> {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Совпадение шаблона со звёздочкой: `*` съедает любое число кусков.
#[allow(unused_variables)]
pub fn matches_wildcard(pattern: &str, path: &str) -> bool {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
