//! Практические задачи экзамена Модуля 24.
//!
//! Проверка из папки `practice`: `cargo test exam`.
//!
//! Модели, логика и кадры — без сети и зависимостей.
//! Эталонные решения: `cargo test --features solutions exam`.

/// Задача 1. Модель UI.
#[allow(unused_variables)]
pub fn ui_model(kind: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Логика заметок.
#[allow(unused_variables)]
pub fn add_valid(store: &mut Vec<String>, text: &str) -> bool {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Поиск.
#[allow(unused_variables)]
pub fn search_indices(notes: &[String], query: &str) -> Vec<usize> {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Бюджет кадра.
#[allow(unused_variables)]
pub fn frame_budget(operations_ms: &[f64], budget_ms: f64) -> f64 {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
