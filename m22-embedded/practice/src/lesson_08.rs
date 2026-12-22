//! Задачи урока 22.8. «Отладка и надёжность».
//!
//! Проверка из папки `practice`: `cargo test lesson_08`.
//!
//! Сторож и слои тестов — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Инструмент по назначению.
#[allow(unused_variables)]
pub fn debug_tool(kind: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Кормление сторожа.
#[allow(unused_variables)]
pub fn watchdog_ok(gaps_ms: &[u32], timeout_ms: u32) -> bool {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Вердикт размера прошивки.
#[allow(unused_variables)]
pub fn firmware_verdict(total_kb: u32, limit_kb: u32) -> String {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Слой теста.
#[allow(unused_variables)]
pub fn test_layer(layer: &str) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Пропущенные кормления.
#[allow(unused_variables)]
pub fn missed_feeds(gaps_ms: &[u32], timeout_ms: u32) -> u32 {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_08_tests.rs"]
mod tests;
