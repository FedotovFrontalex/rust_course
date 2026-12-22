//! Задачи урока 22.2. «`no_std`».
//!
//! Проверка из папки `practice`: `cargo test lesson_02`.
//!
//! Слои и обработчик паники — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Слой библиотеки.
#[allow(unused_variables)]
pub fn std_layers(part: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Есть ли без операционной системы.
#[allow(unused_variables)]
pub fn has_without_os(kind: &str) -> bool {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Роль обработчика паники.
#[allow(unused_variables)]
pub fn panic_handler_role(kind: &str) -> &'static str {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Точка входа.
#[allow(unused_variables)]
pub fn entry_point(kind: &str) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Карта memory.x.
#[allow(unused_variables)]
pub fn memory_x_summary(lines: &[&str]) -> String {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_02_tests.rs"]
mod tests;
