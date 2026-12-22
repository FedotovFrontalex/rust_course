//! Задачи урока 23.1. «Взаимодействие с ОС».
//!
//! Проверка из папки `practice`: `cargo test lesson_01`.
//!
//! Слои доступа и платформы — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Описание слоя.
#[allow(unused_variables)]
pub fn layer_description(layer: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Доступен ли тип без ОС.
#[allow(unused_variables)]
pub fn available_without_os(kind: &str) -> bool {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Дескриптор платформы.
#[allow(unused_variables)]
pub fn descriptor_kind(os: &str) -> &'static str {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Запуск процесса по платформе.
#[allow(unused_variables)]
pub fn process_launch(os: &str) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Батчинг записи.
#[allow(unused_variables)]
pub fn write_call_count(total_bytes: usize, buffer_size: usize) -> usize {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_01_tests.rs"]
mod tests;
