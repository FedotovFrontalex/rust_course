//! Задачи урока 25.4. «Больше оперативной памяти».
//!
//! Проверка из папки `practice`: `cargo test lesson_04`.
//!
//! Пакеты и бюджеты — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Память: поток или весь файл.
#[allow(unused_variables)]
pub fn memory_model(mode: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Пакетов в файле.
#[allow(unused_variables)]
pub fn batches_needed(total_rows: usize, batch_rows: usize) -> usize {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Память колонки.
#[allow(unused_variables)]
pub fn column_memory(rows: usize, bytes_per_value: usize) -> usize {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Бюджет вмещает ли пакет.
#[allow(unused_variables)]
pub fn batch_fits(bytes_needed: usize, ram_budget: usize) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Поток в бюджет.
#[allow(unused_variables)]
pub fn max_batch_rows(bytes_per_row: usize, ram_budget: usize) -> usize {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_04_tests.rs"]
mod tests;
