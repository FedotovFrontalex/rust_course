//! Задачи урока 0.3. Первый проект.
//!
//! Проверка из папки `practice`: `cargo test lesson_03`.
//! Эталонные решения: `cargo test --features solutions lesson_03`.

/// Задача 1. Приветствие нового проекта.
///
/// Возвращает текст, который печатает только что созданный проект.
pub fn hello() -> &'static str {
    todo!()
}

/// Задача 2. Что напечатает программа.
///
/// Возвращает строку, которую напечатает программа из условия задачи.
pub fn printed_line() -> &'static str {
    todo!()
}

/// Задача 3. Аргументы переставили.
///
/// Возвращает строку, которую напечатает программа с переставленными аргументами.
pub fn printed_line_swapped() -> &'static str {
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_03_tests.rs"]
mod tests;
