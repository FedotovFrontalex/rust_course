//! Задачи урока 20.7. «Решения и компромиссы».
//!
//! Проверка из папки `practice`: `cargo test lesson_07`.
//!
//! ADR-ы и вклад — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Имя файла ADR.
#[allow(unused_variables)]
pub fn adr_name(number: u32, slug: &str) -> String {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Этап чтения чужого кода.
#[allow(unused_variables)]
pub fn reading_order(step: &str) -> &'static str {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Отмена решения.
#[allow(unused_variables)]
pub fn supersede(old: u32, new: u32) -> String {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Готовность PR.
#[allow(unused_variables)]
pub fn pr_readiness(title: &str, has_tests: bool) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Заголовок ADR.
#[allow(unused_variables)]
pub fn decision_record(number: u32, status: &str, title: &str) -> String {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_07_tests.rs"]
mod tests;
