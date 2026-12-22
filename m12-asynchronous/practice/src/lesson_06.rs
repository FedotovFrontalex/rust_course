//! Задачи урока 12.6. `Stream`.
//!
//! Проверка из папки `practice`: `cargo test lesson_06`.

use std::time::Duration;

/// Задача 1. Превращает вектор в поток, удваивает каждый элемент и собирает обратно.
#[allow(unused_variables)]
pub async fn double_stream(values: Vec<i32>) -> Vec<i32> {
    // TODO: решите задачу 1
    todo!()
}

/// Задача 2. Поток из `unfold`: `from`, `from - 1`, …, 0; для отрицательного `from` — пусто.
#[allow(unused_variables)]
pub async fn count_down(from: i32) -> Vec<i32> {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. Первый чётный элемент — через `filter` и `next` — или `None`.
#[allow(unused_variables)]
pub async fn first_even(values: Vec<i32>) -> Option<i32> {
    // TODO: решите задачу 3
    todo!()
}

/// Задача 4. Не больше двух ожиданий одновременно; результаты — в порядке готовности.
#[allow(unused_variables)]
pub async fn process_limited(delays: Vec<u64>) -> Vec<u64> {
    // TODO: решите задачу 4
    todo!()
}

/// Задача 5 со звёздочкой. Считает такты интервала, уместившиеся до крайнего срока.
#[allow(unused_variables)]
pub async fn ticks_until(period: Duration, until: Duration) -> usize {
    // TODO: решите задачу 5
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_06_tests.rs"]
mod tests;
