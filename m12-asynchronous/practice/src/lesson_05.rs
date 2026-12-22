//! Задачи урока 12.5. Асинхронные примитивы.
//!
//! Проверка из папки `practice`: `cargo test lesson_05`.

/// Задача 1. `workers` задач по `steps` раз увеличивают значение в `Arc<tokio::sync::Mutex<u32>>`.
/// Возвращает итог.
#[allow(unused_variables)]
pub async fn shared_counter(workers: u32, steps: u32) -> u32 {
    // TODO: решите задачу 1
    todo!()
}

/// Задача 2. `count` задач присылают в канал `mpsc` удвоенные номера (нумерация с единицы).
/// Возвращает отсортированные результаты.
#[allow(unused_variables)]
pub async fn collect_results(count: usize) -> Vec<u64> {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. Запускает работника и ждёт ответ через `oneshot`.
/// Если работник исчез, не ответив, возвращает `Err("работник не ответил")`.
#[allow(unused_variables)]
pub async fn ask_worker(value: u64, worker_exists: bool) -> Result<u64, String> {
    // TODO: решите задачу 3
    todo!()
}

/// Задача 4. Рассылает `message` `listeners` подписчикам канала `broadcast`
/// и возвращает число получивших его.
#[allow(unused_variables)]
pub async fn fan_out(message: u32, listeners: usize) -> usize {
    // TODO: решите задачу 4
    todo!()
}

/// Задача 5 со звёздочкой. Пропускает `jobs` задач через семафор с `permits` разрешениями.
/// Возвращает наибольшее число задач, работавших одновременно.
#[allow(unused_variables)]
pub async fn limited_jobs(jobs: u32, permits: usize) -> usize {
    // TODO: решите задачу 5
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_05_tests.rs"]
mod tests;
