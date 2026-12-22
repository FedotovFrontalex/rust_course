//! Практические задачи экзамена Модуля 25.
//!
//! Проверка из папки `practice`: `cargo test exam`.
//!
//! Модели, пакеты и группы — без сети и зависимостей.
//! Эталонные решения: `cargo test --features solutions exam`.

/// Задача 1. Модель хранения.
#[allow(unused_variables)]
pub fn storage_model(kind: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Пакеты.
#[allow(unused_variables)]
pub fn batches_needed(total_rows: usize, batch_rows: usize) -> usize {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Средний по группам.
#[allow(unused_variables)]
pub fn mean_by_group(values: &[(String, u32)]) -> Vec<(String, f64)> {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Строка отчёта.
#[allow(unused_variables)]
pub fn report_line(name: &str, value: f64) -> String {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
