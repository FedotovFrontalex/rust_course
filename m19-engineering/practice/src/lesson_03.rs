//! Задачи урока 19.3. «Безопасность зависимостей».
//!
//! Проверка из папки `practice`: `cargo test lesson_03`.
//!
//! Категории и белый список — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Категория severity.
#[allow(unused_variables)]
pub fn severity_level(score: u8) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Вердикт аудита.
#[allow(unused_variables)]
pub fn audit_verdict(vulnerabilities: u32, warnings: u32) -> &'static str {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Белый список лицензий.
#[allow(unused_variables)]
pub fn license_allowed(license: &str) -> bool {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Описание проверки cargo-deny.
#[allow(unused_variables)]
pub fn deny_section(kind: &str) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Дубликаты версий.
#[allow(unused_variables)]
pub fn duplicate_versions(deps: &[&str]) -> Vec<String> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_03_tests.rs"]
mod tests;
