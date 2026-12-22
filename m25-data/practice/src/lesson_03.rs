//! Задачи урока 25.3. «Форматы данных».
//!
//! Проверка из папки `practice`: `cargo test lesson_03`.
//!
//! Форматы и кодеки — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Формат по задаче.
#[allow(unused_variables)]
pub fn format_for(task: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Модель формата.
#[allow(unused_variables)]
pub fn format_model(format: &str) -> &'static str {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Признак Parquet.
#[allow(unused_variables)]
pub fn is_analytical(compressed: bool, columnar: bool, schema_in_file: bool) -> bool {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Расширение файла.
#[allow(unused_variables)]
pub fn format_by_extension(extension: &str) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Выбор сжатия.
#[allow(unused_variables)]
pub fn compression_for(use_case: &str) -> &'static str {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_03_tests.rs"]
mod tests;
