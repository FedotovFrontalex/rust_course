//! Задачи урока 21.8. «WASI и серверный Wasm».
//!
//! Проверка из папки `practice`: `cargo test lesson_08`.
//!
//! Права, интерфейсы и изоляция — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Цель WASI.
#[allow(unused_variables)]
pub fn wasi_target(new_style: bool) -> &'static str {
    // TODO: решите задачу 1
    // Комментарий: имя wasm32-wasi переименовано в wasm32-wasip1 с Rust 1.78.
    todo!("решите задачу 1")
}

/// Задача 2. Права модуля.
#[allow(unused_variables)]
pub fn has_rights(rights: &[&str], needed: &str) -> bool {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Уровень интерфейса.
#[allow(unused_variables)]
pub fn interface_level(kind: &str) -> &'static str {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Жизненный цикл Wasmtime.
#[allow(unused_variables)]
pub fn runtime_order(steps: &[&str]) -> bool {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Изоляция плагинов.
#[allow(unused_variables)]
pub fn sandbox_report(plugins: &[(&str, &[&str])]) -> Vec<String> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_08_tests.rs"]
mod tests;
