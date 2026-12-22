//! Задачи урока 8.2. Файлы.
//!
//! Проверка из папки `practice`: `cargo test lesson_02`.
//!
//! Подмодули урока лежат в соседней папке `lesson_02/`.

/// Работа с текстом.
pub mod text;

/// Числа.
pub mod stats;

/// Отчёты.
pub mod report;

/// Реэкспорт: обе функции доступны прямо из `lesson_02`.
pub use stats::average;
pub use text::word_count;

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_02_tests.rs"]
mod tests;
