//! Задачи урока 12.4. Таймауты и выбор.
//!
//! Проверка из папки `practice`: `cargo test lesson_04`.

use std::time::Duration;

/// Задача 1. Ждёт `delay` под таймаутом `limit`. Успели — `Some` с числом
/// миллисекунд задержки, время вышло — `None`.
#[allow(unused_variables)]
pub async fn answer_or_none(delay: Duration, limit: Duration) -> Option<u64> {
    // TODO: решите задачу 1
    todo!()
}

/// Задача 2. Запускает два таймера и возвращает `"левая"` или `"правая"` —
/// в зависимости от того, какой сработал первым.
#[allow(unused_variables)]
pub async fn first_ready(left: Duration, right: Duration) -> &'static str {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. Считает такты длиной `period`, уместившиеся до крайнего срока
/// (текущий момент плюс `until`).
#[allow(unused_variables)]
pub async fn ticks_before(period: Duration, until: Duration) -> u32 {
    // TODO: решите задачу 3
    todo!()
}

/// Задача 4. Считает, скольким задержкам из `delays` хватило предела `limit`.
#[allow(unused_variables)]
pub async fn responses_in_time(delays: Vec<Duration>, limit: Duration) -> usize {
    // TODO: решите задачу 4
    todo!()
}

/// Задача 5 со звёздочкой. Пропускает первый мгновенный такт интервала,
/// дожидается ещё `count` тактов и возвращает прошедшее время.
#[allow(unused_variables)]
pub async fn steady_ticks(period: Duration, count: u32) -> Duration {
    // TODO: решите задачу 5
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_04_tests.rs"]
mod tests;
