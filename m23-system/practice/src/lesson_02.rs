//! Задачи урока 23.2. «Файлы и дескрипторы».
//!
//! Проверка из папки `practice`: `cargo test lesson_02`.
//!
//! Режимы и события — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Режимы OpenOptions.
#[allow(unused_variables)]
pub fn open_mode(create: bool, truncate: bool, append: bool) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Атомарное создание.
#[allow(unused_variables)]
pub fn create_result(exists: bool) -> &'static str {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Права в восьмеричной записи.
#[allow(unused_variables)]
pub fn mode_describes(mode: u32) -> &'static str {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Путь обхода.
#[allow(unused_variables)]
pub fn walk_depth_limit(max_depth: u32, actual_depth: u32) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. События наблюдателя.
#[allow(unused_variables)]
pub fn event_summary(events: &[&str]) -> String {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_02_tests.rs"]
mod tests;
