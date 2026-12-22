//! Задачи урока 20.6. «Ошибки приложения».
//!
//! Проверка из папки `practice`: `cargo test lesson_06`.
//!
//! Тексты ошибок и цепочки — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Ошибки приложения — дано.
#[derive(Debug, PartialEq)]
pub enum AppError {
    NotFound { id: u64 },
    EmptyText,
    Timeout,
}

/// Задача 1. Текст ошибки.
#[allow(unused_variables)]
pub fn error_display(error: &AppError) -> String {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Классификация статуса.
#[allow(unused_variables)]
pub fn classify(status: u32) -> AppError {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Контекст к ошибке.
#[allow(unused_variables)]
pub fn context_line(base: &str, detail: &str) -> String {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Ранний выход.
#[allow(unused_variables)]
pub fn bail_check(text: &str) -> Result<&str, String> {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Отчёт цепочки.
#[allow(unused_variables)]
pub fn chain_report(parts: &[String]) -> String {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_06_tests.rs"]
mod tests;
