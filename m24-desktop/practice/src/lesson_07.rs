//! Задачи урока 24.7. «Архитектура и тестирование».
//!
//! Проверка из папки `practice`: `cargo test lesson_07`.
//!
//! Слои и бюджеты — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Слой по ответственности.
#[allow(unused_variables)]
pub fn layer_for(responsibility: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Тест по слою.
#[allow(unused_variables)]
pub fn test_kind(layer: &str) -> &'static str {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Плавность кадра.
#[allow(unused_variables)]
pub fn frame_smooth(frame_ms: f64, budget_ms: f64) -> &'static str {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Вынос из кадра.
#[allow(unused_variables)]
pub fn frame_safe(operation: &str) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Бюджет кадра.
#[allow(unused_variables)]
pub fn frame_budget(operations_ms: &[f64], budget_ms: f64) -> f64 {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_07_tests.rs"]
mod tests;
