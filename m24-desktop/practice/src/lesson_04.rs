//! Задачи урока 24.4. «Slint».
//!
//! Проверка из папки `practice`: `cargo test lesson_04`.
//!
//! Разметка и свойства — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Элементы Slint.
#[allow(unused_variables)]
pub fn slint_element(element: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Свойство из Rust.
#[allow(unused_variables)]
pub fn property_call(direction: &str) -> &'static str {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Модель связей.
#[allow(unused_variables)]
pub fn binding_kind(text: &str) -> &'static str {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Сравнение фреймворков.
#[allow(unused_variables)]
pub fn gui_comparison(framework: &str) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Счётчик через свойства.
#[allow(unused_variables)]
pub fn counter_property(current: i32, clicks: &[&str]) -> i32 {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_04_tests.rs"]
mod tests;
