//! Эталонные решения задач урока 20.6. «Ошибки приложения».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_06`.

/// Задача 1. Ошибки приложения — дано.
#[derive(Debug, PartialEq)]
pub enum AppError {
    NotFound { id: u64 },
    EmptyText,
    Timeout,
}

/// Задача 1. Текст ошибки.
pub fn error_display(error: &AppError) -> String {
    match error {
        AppError::NotFound { id } => format!("заметка {id} не найдена"),
        AppError::EmptyText => String::from("текст пуст"),
        AppError::Timeout => String::from("истёк срок"),
    }
}

/// Задача 2. Классификация статуса.
pub fn classify(status: u32) -> AppError {
    match status {
        404 => AppError::NotFound { id: 404 },
        400 => AppError::EmptyText,
        _ => AppError::Timeout,
    }
}

/// Задача 3. Контекст к ошибке.
pub fn context_line(base: &str, detail: &str) -> String {
    format!("{base}: {detail}")
}

/// Задача 4. Ранний выход.
pub fn bail_check(text: &str) -> Result<&str, String> {
    if text.trim().is_empty() {
        return Err(String::from("текст пуст"));
    }
    Ok(text.trim())
}

/// Задача 5 со звёздочкой. Отчёт цепочки.
pub fn chain_report(parts: &[String]) -> String {
    parts.join(": ")
}

#[cfg(test)]
#[path = "../lesson_06_tests.rs"]
mod tests;
