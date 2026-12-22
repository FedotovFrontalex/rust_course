//! Задачи урока 22.3. «Первый запуск».
//!
//! Проверка из папки `practice`: `cargo test lesson_03`.
//!
//! Ритм мигалки и ШИМ — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Ритм мигалки.
#[allow(unused_variables)]
pub fn blink_pattern(cycles: u32) -> Vec<&'static str> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Цель по чипу.
#[allow(unused_variables)]
pub fn flash_target(chip: &str) -> &'static str {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Команда прошивки.
#[allow(unused_variables)]
pub fn flash_command(chip: &str) -> String {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Формат журнала.
#[allow(unused_variables)]
pub fn defmt_vs_std(kind: &str) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Скважность ШИМ.
#[allow(unused_variables)]
pub fn duty_percent(hi_ms: u32, period_ms: u32) -> u32 {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_03_tests.rs"]
mod tests;
