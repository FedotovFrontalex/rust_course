//! Задачи урока 24.5. «Tauri».
//!
//! Проверка из папки `practice`: `cargo test lesson_05`.
//!
//! Команды и полномочия — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Части Tauri.
#[allow(unused_variables)]
pub fn tauri_part(part: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Команда по имени.
#[allow(unused_variables)]
pub fn command_shape(name: &str, args: &[(&str, &str)]) -> String {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Модель полномочий.
#[allow(unused_variables)]
pub fn permission_granted(allowed: &[&str], requested: &str) -> &'static str {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Размер приложения.
#[allow(unused_variables)]
pub fn app_size(with_browser: bool) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Канал события.
#[allow(unused_variables)]
pub fn event_flow(source: &str, target: &str) -> String {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_05_tests.rs"]
mod tests;
