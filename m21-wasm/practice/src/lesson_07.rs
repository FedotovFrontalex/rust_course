//! Задачи урока 21.7. «Отладка, тестирование, размер».
//!
//! Проверка из папки `practice`: `cargo test lesson_07`.
//!
//! Отчёты размера и кадры — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Эффект хука паники.
#[allow(unused_variables)]
pub fn panic_hook_effect(kind: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Раннер тестов.
#[allow(unused_variables)]
pub fn test_runner(goal: &str) -> &'static str {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Вердикт бюджета.
#[allow(unused_variables)]
pub fn size_verdict(total_kb: u32, limit_kb: u32) -> String {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Отчёт размера.
#[allow(unused_variables)]
pub fn size_report(items: &[(&str, u32)]) -> Vec<String> {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Кадры с source maps.
#[allow(unused_variables)]
pub fn mapped_frames(frames: &[&str]) -> usize {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_07_tests.rs"]
mod tests;
