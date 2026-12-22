//! Задачи урока 20.5. «Границы крейтов».
//!
//! Проверка из папки `practice`: `cargo test lesson_05`.
//!
//! Workspace, фичи и видимость — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Члены workspace.
#[allow(unused_variables)]
pub fn member_count(members: &[&str]) -> usize {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Строка опциональной зависимости.
#[allow(unused_variables)]
pub fn optional_dep(name: &str, version: &str) -> String {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Строка default-фич.
#[allow(unused_variables)]
pub fn default_feature_line(features: &[&str]) -> String {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Видимость элемента.
#[allow(unused_variables)]
pub fn visibility_check(item_path: &str) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Унификация фич.
#[allow(unused_variables)]
pub fn affected_crates(target: &str, table: &[(&str, &[&str])]) -> Vec<String> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_05_tests.rs"]
mod tests;
