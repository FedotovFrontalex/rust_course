//! Задачи урока 17.6. «Промежуточное ПО в Axum».
//!
//! Проверка из папки `practice`: `cargo test lesson_06`.
//!
//! Слои `tower-http` и слой-функция — запросы через `oneshot`, без сети.
//! Задача 5 — со звёздочкой.

use std::sync::atomic::AtomicUsize;
use std::sync::Arc;

use axum::Router;

/// Задача 1. Маршрутизатор с медленным обработчиком.
#[allow(unused_variables)]
pub fn slow_router() -> Router {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 1. Маршрутизатор с мгновенным ответом.
#[allow(unused_variables)]
pub fn fast_router() -> Router {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Надевает слой таймаута на сто миллисекунд.
#[allow(unused_variables)]
pub fn with_timeout(app: Router) -> Router {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Надевает слой предела тела на 64 байта.
#[allow(unused_variables)]
pub fn with_limit(app: Router) -> Router {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Надевает слой-функцию с заголовком `x-marker: ok`.
#[allow(unused_variables)]
pub fn with_marker(app: Router) -> Router {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Надевает слой-счётчик с общим состоянием.
#[allow(unused_variables)]
pub fn counted(app: Router, counter: Arc<AtomicUsize>) -> Router {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}
