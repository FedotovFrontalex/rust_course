//! Задачи урока 12.9. Надёжность.
//!
//! Проверка из папки `practice`: `cargo test lesson_09`.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use tokio_util::task::AbortOnDropHandle;

/// Задача 1. Считает раунды по 5 мс, пока токен не отменён; возвращает число законченных раундов.
#[allow(unused_variables)]
pub async fn stop_when_cancelled(token: CancellationToken) -> u32 {
    // TODO: решите задачу 1
    todo!()
}

/// Задача 2. Шаги по 5 мс с проверкой токена перед каждым; на выходе записывает `true` в `closed`.
/// Возвращает число выполненных шагов.
#[allow(unused_variables)]
pub async fn run_steps(token: CancellationToken, steps: u32, closed: Arc<AtomicBool>) -> u32 {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. Создаёт корневой токен и `count` дочерних, отменяет дочерний номер `index`,
/// затем корень. Результат: (`корень отменён после отмены дочернего`, `флаги дочерних после`).
#[allow(unused_variables)]
pub fn stop_one(count: usize, index: usize) -> (bool, Vec<bool>) {
    // TODO: решите задачу 3
    todo!()
}

/// Задача 4. Запускает задачу: 30 мс паузы, затем `true` в `finished` и результат `value`.
/// Возвращает дескриптор, обёрнутый в `AbortOnDropHandle`.
#[allow(unused_variables)]
pub fn spawn_guarded(value: u64, finished: Arc<AtomicBool>) -> AbortOnDropHandle<u64> {
    // TODO: решите задачу 4
    todo!()
}

/// Задача 5 со звёздочкой. Собирает значения из канала до закрытия канала, отмены токена
/// или истечения `limit`. Возвращает всё собранное.
#[allow(unused_variables)]
pub async fn drain_within(
    rx: mpsc::Receiver<u64>, token: CancellationToken, limit: Duration,
) -> Vec<u64> {
    // TODO: решите задачу 5
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_09_tests.rs"]
mod tests;
