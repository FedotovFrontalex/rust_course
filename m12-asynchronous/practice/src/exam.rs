//! Практические задачи экзамена по Модулю 12.
//!
//! Проверка из папки `practice`: `cargo test exam`.

use std::time::Duration;

/// Задача 1. Зеркало: отвечает через 5–24 мс; адрес с `bad` возвращает ошибку.
pub async fn mirror(url: String) -> Result<usize, String> {
    let delay = url.len() as u64 % 20 + 5;
    tokio::time::sleep(Duration::from_millis(delay)).await;

    if url.contains("bad") {
        Err(format!("{url} недоступно"))
    } else {
        Ok(url.len())
    }
}

/// Задача 1. Опрашивает все зеркала одновременно и возвращает адрес и размер
/// первого успешного ответа; `None`, если не ответил никто.
#[allow(unused_variables)]
pub async fn first_ready(mirrors: Vec<String>) -> Option<(String, usize)> {
    // TODO: решите задачу 1
    todo!()
}

/// Задача 2. Значения идут по каналу с пределом `capacity` к `workers` задачам,
/// каждая удваивает полученное. Результат — по возрастанию.
#[allow(unused_variables)]
pub async fn doubled_all(values: Vec<u32>, workers: usize, capacity: usize) -> Vec<u32> {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. Вызывает `probe`; при `true` возвращает `true`, иначе ждёт `pause`
/// и повторяет. Когда с первого вызова прошло `limit` — возвращает `false`.
#[allow(unused_variables)]
pub async fn poll_until_ready(
    probe: impl AsyncFn() -> bool, pause: Duration, limit: Duration,
) -> bool {
    // TODO: решите задачу 3
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
