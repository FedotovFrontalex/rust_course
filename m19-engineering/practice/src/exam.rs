//! Практические задачи экзамена Модуля 19.
//!
//! Проверка из папки `practice`: `cargo test exam`.
//!
//! Версии, changelog и артефакты — без сети и зависимостей.
//! Эталонные решения: `cargo test --features solutions exam`.

/// Ошибка разбора номера версии (задача 1).
#[derive(Debug, PartialEq)]
pub enum VersionError {
    BadNumber,
}

/// Задача 1. Новая версия по последствиям изменения.
#[allow(unused_variables)]
pub fn next_version(current: &str, breaking: bool, features: bool) -> Result<String, VersionError> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 1. Тег релиза.
#[allow(unused_variables)]
pub fn tag_for(version: &str) -> String {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Запись changelog.
#[allow(unused_variables)]
pub fn changelog_entry(version: &str, date: &str, changes: &[&str]) -> String {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Имя артефакта.
#[allow(unused_variables)]
pub fn release_asset_name(name: &str, version: &str, target: &str) -> String {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Остановка контейнера.
#[allow(unused_variables)]
pub fn stop_sequence(timeout_secs: u32) -> String {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
