//! Эталонные решения задач урока 0.3. Первый проект.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_03`.

/// Задача 1. Приветствие нового проекта.
pub fn hello() -> &'static str {
    "Hello, world!"
}

/// Задача 2. Что напечатает программа.
pub fn printed_line() -> &'static str {
    "Rust: версия 1.0 вышла в 2015 году"
}

/// Задача 3. Аргументы переставили.
pub fn printed_line_swapped() -> &'static str {
    "В 2015 году вышла версия 1.0"
}

#[cfg(test)]
#[path = "../lesson_03_tests.rs"]
mod tests;
