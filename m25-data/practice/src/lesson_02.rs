//! Задачи урока 25.2. «Polars».
//!
//! Проверка из папки `practice`: `cargo test lesson_02`.
//!
//! Фреймы, выражения и планы — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Жадный против ленивого.
#[allow(unused_variables)]
pub fn frame_mode(kind: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Описание выражения.
#[allow(unused_variables)]
pub fn expr_description(op: &str, column: &str) -> String {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Средний по группам.
#[allow(unused_variables)]
pub fn mean_by_group(values: &[(String, u32)]) -> Vec<(String, f64)> {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Оптимизация проекции.
#[allow(unused_variables)]
pub fn projected_columns(all: &[&str], used: &[&str]) -> usize {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Цепочка операций.
#[allow(unused_variables)]
pub fn plan_cost(steps: &[(&str, usize)]) -> usize {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_02_tests.rs"]
mod tests;
