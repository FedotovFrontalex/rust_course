//! Задачи урока 23.6. «Время и сведения о системе».
//!
//! Проверка из папки `practice`: `cargo test lesson_06`.
//!
//! Часы и переменные — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Часы для задачи.
#[allow(unused_variables)]
pub fn clock_for(task: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Переменная с умолчанием.
#[allow(unused_variables)]
pub fn env_or(value: Option<String>, default: &str) -> String {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Порт из переменной.
#[allow(unused_variables)]
pub fn parse_port(value: Option<&str>) -> u16 {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Дельта снимков.
#[allow(unused_variables)]
pub fn cpu_delta(first: u32, second: u32) -> u32 {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Отчёт памяти.
#[allow(unused_variables)]
pub fn memory_report(total_kb: u32, used_kb: u32) -> String {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_06_tests.rs"]
mod tests;
