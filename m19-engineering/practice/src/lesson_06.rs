//! Задачи урока 19.6. «Контейнеры и деплой».
//!
//! Проверка из папки `practice`: `cargo test lesson_06`.
//!
//! Инструкции Dockerfile и сигналы — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Число этапов сборки.
#[allow(unused_variables)]
pub fn dockerfile_stages(lines: &[&str]) -> usize {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Флаг проброса порта.
#[allow(unused_variables)]
pub fn port_flag(inner: u16, outer: u16) -> String {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Последовательность остановки.
#[allow(unused_variables)]
pub fn stop_sequence(timeout_secs: u32) -> String {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Статический бинарник.
#[allow(unused_variables)]
pub fn is_static(ldd_line: &str) -> bool {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Слои образа.
#[allow(unused_variables)]
pub fn layer_count(instructions: &[&str]) -> usize {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_06_tests.rs"]
mod tests;
