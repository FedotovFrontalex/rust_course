//! Эталонные решения задач урока 8.2.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_02`.
//!
//! Подмодули решений лежат в соседней папке `lesson_02/`.

/// Работа с текстом.
pub mod text;

/// Числа.
pub mod stats;

/// Отчёты.
pub mod report;

/// Реэкспорт.
pub use stats::average;
pub use text::word_count;

#[cfg(test)]
#[path = "../lesson_02_tests.rs"]
mod tests;
