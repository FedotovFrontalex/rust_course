//! Задачи урока 25.1. «Колоночная модель Arrow».
//!
//! Проверка из папки `practice`: `cargo test lesson_01`.
//!
//! Модели, пакеты и срезы — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Модель хранения.
#[allow(unused_variables)]
pub fn storage_model(kind: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Число страниц пакета.
#[allow(unused_variables)]
pub fn batch_pages(rows: usize, batch_size: usize) -> usize {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Схема полей.
#[allow(unused_variables)]
pub fn schema_fields(fields: &[(&str, &str)]) -> String {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Срез массива.
#[allow(unused_variables)]
pub fn slice_bounds(len: usize, offset: usize, slice_len: usize) -> Result<usize, &'static str> {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Размер буфера.
#[allow(unused_variables)]
pub fn buffer_bytes(values: &[i64]) -> usize {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_01_tests.rs"]
mod tests;
