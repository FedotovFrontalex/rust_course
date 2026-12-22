//! Задачи урока 11.3. Каналы.
//!
//! Проверка из папки `practice`: `cargo test lesson_03`.
//! Зависший тест почти всегда значит, что канал не закрывается: жив отправитель.

use std::sync::mpsc;

/// Задача 1. Поток отправляет числа от `from` до 1; функция собирает их
/// до закрытия канала.
#[allow(unused_variables)]
pub fn countdown(from: u64) -> Vec<u64> {
    // TODO: решите задачу 1
    todo!()
}

/// Задача 2. Числа уходят в поток по одному каналу и возвращаются
/// квадратами по второму; порядок сохраняется.
#[allow(unused_variables)]
pub fn squares_via_thread(numbers: Vec<u64>) -> Vec<u64> {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. На каждую часть — поток; суммы частей приходят по одному каналу.
#[allow(unused_variables)]
pub fn total_from_parts(parts: Vec<Vec<u64>>) -> u64 {
    // TODO: решите задачу 3
    todo!()
}

/// Задача 4. Забирает из очереди всё и возвращает последнее; не ждёт.
#[allow(unused_variables)]
pub fn latest<T>(receiver: &mpsc::Receiver<T>) -> Option<T> {
    // TODO: решите задачу 4
    todo!()
}

/// Задача 5 со звёздочкой. Пул работников с общей очередью возвращает
/// результаты в порядке задач.
#[allow(unused_variables)]
pub fn run_with_pool(size: usize, jobs: Vec<Box<dyn FnOnce() -> u64 + Send>>) -> Vec<u64> {
    // TODO: решите задачу 5
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_03_tests.rs"]
mod tests;
