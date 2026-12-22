//! Задачи урока 15.5. «HTTP-клиент».
//!
//! Проверка из папки `practice`: `cargo test lesson_05`.
//!
//! Сеть не нужна: решения клиента — классификация ответов, паузы и план
//! повторов — проверяются на типах `StatusCode` и `Method` крейта `reqwest`.
//! Задача 5 — со звёздочкой.

use std::time::Duration;

use reqwest::{Method, StatusCode};

/// Задача 1. Называет класс ответа по коду состояния.
#[allow(unused_variables)]
pub fn describe(status: StatusCode) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Превращает заголовок `Retry-After` с числом секунд в длительность.
#[allow(unused_variables)]
pub fn retry_after(value: Option<&str>) -> Option<Duration> {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Разрешает повтор только идемпотентным запросам по временной причине.
#[allow(unused_variables)]
pub fn should_retry(method: &Method, status: Option<StatusCode>) -> bool {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Пауза перед повтором номер `attempt` с учётом случайной добавки.
#[allow(unused_variables)]
pub fn backoff(attempt: u32, jitter: Duration) -> Duration {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Паузы перед повторами по журналу ответов.
#[allow(unused_variables)]
pub fn retry_plan(outcomes: &[Result<StatusCode, ()>], method: &Method) -> Vec<Duration> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_05_tests.rs"]
mod tests;
