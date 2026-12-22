//! Задачи урока 24.6. «Интеграция с ОС».
//!
//! Проверка из папки `practice`: `cargo test lesson_06`.
//!
//! Диалоги и слои — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Инструмент интеграции.
#[allow(unused_variables)]
pub fn os_tool(task: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Результат диалога.
#[allow(unused_variables)]
pub fn dialog_result(path: Option<&str>) -> String {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Фильтр диалога.
#[allow(unused_variables)]
pub fn filter_accepted(extension: &str, allowed: &[&str]) -> bool {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Слой интеграции.
#[allow(unused_variables)]
pub fn layer_of(kind: &str) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Доступность метки.
#[allow(unused_variables)]
pub fn accessibility_ok(label: &str) -> bool {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_06_tests.rs"]
mod tests;
