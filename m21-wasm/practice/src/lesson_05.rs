//! Задачи урока 21.5. «Браузерное API».
//!
//! Проверка из папки `practice`: `cargo test lesson_05`.
//!
//! DOM, события и хранилище — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Цепочка DOM.
#[allow(unused_variables)]
pub fn element_chain(id: &str) -> String {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Событие по имени.
#[allow(unused_variables)]
pub fn listener_event(event: &str) -> &'static str {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Время жизни замыкания.
#[allow(unused_variables)]
pub fn closure_risk(mode: &str) -> &'static str {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Чтение хранилища.
#[allow(unused_variables)]
pub fn storage_get(key: &str) -> String {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Цепочка fetch.
#[allow(unused_variables)]
pub fn fetch_steps(url: &str, steps: &[&str]) -> String {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_05_tests.rs"]
mod tests;
