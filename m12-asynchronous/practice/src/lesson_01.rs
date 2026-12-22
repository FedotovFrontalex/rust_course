//! Задачи урока 12.1. Зачем нужен async.
//!
//! Проверка из папки `practice`: `cargo test lesson_01`.

use std::time::Duration;

/// Задача 1. Заводит по потоку на каждое значение из `delays`: поток спит своё время.
/// Возвращает, сколько прошло от запуска до окончания последнего потока.
#[allow(unused_variables)]
pub fn wait_in_threads(delays: &[Duration]) -> Duration {
    // TODO: решите задачу 1
    todo!()
}

/// Задача 2. Заводит по задаче на каждое значение из `delays` — с асинхронной паузой;
/// дожидается всех и возвращает прошедшее время.
#[allow(unused_variables)]
pub async fn wait_in_tasks(delays: Vec<Duration>) -> Duration {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. Опрашивает сайты одновременно: задержка ответа сайта —
/// `10 + длина имени * 5` миллисекунд. Возвращает число опрошенных сайтов.
#[allow(unused_variables)]
pub async fn ping_all(sites: Vec<String>) -> usize {
    // TODO: решите задачу 3
    todo!()
}

/// Задача 4. Для каждого сайта делает паузу `delay` — строго по очереди.
/// Возвращает число сайтов.
#[allow(unused_variables)]
pub async fn warm_up(sites: &[&str], delay: Duration) -> u32 {
    // TODO: решите задачу 4
    todo!()
}

/// Задача 5 со звёздочкой. `waves` раз запускает `count` задач с паузой `delay`;
/// следующая волна — после окончания предыдущей. Возвращает число выполненных задач.
#[allow(unused_variables)]
pub async fn in_waves(count: usize, delay: Duration, waves: usize) -> usize {
    // TODO: решите задачу 5
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_01_tests.rs"]
mod tests;
