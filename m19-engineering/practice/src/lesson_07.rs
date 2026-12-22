//! Задачи урока 19.7. «Отладка и ревью».
//!
//! Проверка из папки `practice`: `cargo test lesson_07`.
//!
//! Трассировка и чек-лист — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Уровень трассировки.
#[allow(unused_variables)]
pub fn backtrace_level(env_value: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Инструмент отладки.
#[allow(unused_variables)]
pub fn debug_tool(kind: &str) -> &'static str {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Вопрос ревью по пункту.
#[allow(unused_variables)]
pub fn review_question(item: &str) -> &'static str {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Оценка размера PR.
#[allow(unused_variables)]
pub fn pr_size(lines: u32) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Файлы из трассировки.
#[allow(unused_variables)]
pub fn backtrace_files(lines: &[&str]) -> Vec<String> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_07_tests.rs"]
mod tests;
