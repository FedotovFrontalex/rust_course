//! Задачи урока 12.3. Tokio.
//!
//! Проверка из папки `practice`: `cargo test lesson_03`.

/// Задача 1. Обычная функция: создаёт однопоточный рантайм и запускает в нём
/// по задаче на сайт с паузой 5 мс. Возвращает число сайтов.
#[allow(unused_variables)]
pub fn ping_count(sites: Vec<String>) -> usize {
    // TODO: решите задачу 1
    todo!()
}

/// Задача 2. Запускает задачу по коду: `0` — задача паникует, отрицательный код —
/// задача отменяется. Неудачу превращает в `Err` с описанием.
#[allow(unused_variables)]
pub async fn run_job(code: i32) -> Result<String, String> {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. По задаче на каждое число: пауза `value` мс и результат `value * 2`.
/// Возвращает результаты в порядке возрастания.
#[allow(unused_variables)]
pub async fn double_all(values: Vec<u64>) -> Vec<u64> {
    // TODO: решите задачу 3
    todo!()
}

/// Задача 4. Сумму квадратов для каждого числа считает `spawn_blocking`.
#[allow(unused_variables)]
pub async fn sum_of_squares(parts: Vec<u64>) -> u64 {
    // TODO: решите задачу 4
    todo!()
}

/// Задача 5 со звёздочкой. Отправляет сообщение эхо-серверу на `127.0.0.1:0`
/// и возвращает то, что пришло обратно.
#[allow(unused_variables)]
pub async fn echo_round_trip(message: &str) -> std::io::Result<String> {
    // TODO: решите задачу 5
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_03_tests.rs"]
mod tests;
