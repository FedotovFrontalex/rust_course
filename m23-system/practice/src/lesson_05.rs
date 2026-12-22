//! Задачи урока 23.5. «Процессы и сигналы».
//!
//! Проверка из папки `practice`: `cargo test lesson_05`.
//!
//! Сигналы и конвейеры — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Назначение сигнала.
#[allow(unused_variables)]
pub fn signal_meaning(signal: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Канал конвейера.
#[allow(unused_variables)]
pub fn pipeline_connections(stages: usize) -> usize {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Знак дренажа.
#[allow(unused_variables)]
pub fn drain_line(signal: &str, saved: bool) -> String {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Код выхода.
#[allow(unused_variables)]
pub fn exit_code(success: bool, drained: bool) -> i32 {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Многократный Ctrl+C.
#[allow(unused_variables)]
pub fn ctrl_c_protocol(signals: &[&str], drain_done: bool) -> u32 {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_05_tests.rs"]
mod tests;
