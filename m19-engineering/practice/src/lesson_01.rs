//! Задачи урока 19.1. «Совместимость и версии».
//!
//! Проверка из папки `practice`: `cargo test lesson_01`.
//!
//! Версии, каретка и SemVer — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Выбор номера версии.
#[allow(unused_variables)]
pub fn bump_version(version: &str, breaking: bool, features: bool) -> String {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Каретка и совместимость.
#[allow(unused_variables)]
pub fn is_caret_compatible(requirement: &str, version: &str) -> bool {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Отчёт о MSRV.
#[allow(unused_variables)]
pub fn msrv_report(toolchain: u32, required: u32) -> &'static str {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Сообщение об устаревании.
#[allow(unused_variables)]
pub fn deprecation_note(since: &str, instead: &str) -> String {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Нарушения SemVer.
#[allow(unused_variables)]
pub fn semver_violations(old: &[&str], new: &[&str]) -> Vec<String> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_01_tests.rs"]
mod tests;
