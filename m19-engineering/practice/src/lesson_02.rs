//! Задачи урока 19.2. «Публикация крейта».
//!
//! Проверка из папки `practice`: `cargo test lesson_02`.
//!
//! Имена пакетов и метаданные — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Имя пакета.
#[allow(unused_variables)]
pub fn package_filename(name: &str, version: &str) -> String {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Готовность манифеста.
#[allow(unused_variables)]
pub fn metadata_complete(has_description: bool, has_license: bool) -> &'static str {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Запись в changelog.
#[allow(unused_variables)]
pub fn changelog_entry(version: &str, date: &str, changes: &[&str]) -> String {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Ссылка на документацию.
#[allow(unused_variables)]
pub fn docs_link(name: &str, version: &str) -> String {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Проблемы пакета.
#[allow(unused_variables)]
pub fn package_issues(files: &[&str], size_kb: u64, limit_kb: u64) -> Vec<String> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_02_tests.rs"]
mod tests;
