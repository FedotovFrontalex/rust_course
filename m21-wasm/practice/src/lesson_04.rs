//! Задачи урока 21.4. «Обмен данными».
//!
//! Проверка из папки `practice`: `cargo test lesson_04`.
//!
//! Копии и пакеты — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Байты через границу.
#[allow(unused_variables)]
pub fn memory_footprint(strings: &[&str]) -> usize {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Цена поштучных вызовов.
#[allow(unused_variables)]
pub fn copy_cost(calls: u32, per_call_bytes: usize) -> usize {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. JS-представление типа.
#[allow(unused_variables)]
pub fn js_type_of(kind: &str) -> &'static str {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Объект без JSON-строки.
#[allow(unused_variables)]
pub fn object_json(name: &str, version: u32) -> String {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Байт пакетного вызова.
#[allow(unused_variables)]
pub fn batch_total(items: u32, per_item_bytes: usize, overhead_bytes: usize) -> usize {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_04_tests.rs"]
mod tests;
