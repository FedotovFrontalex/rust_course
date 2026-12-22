//! Эталонные решения задач урока 24.7. «Архитектура и тестирование».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_07`.

/// Задача 1. Слой по ответственности.
pub fn layer_for(responsibility: &str) -> &'static str {
    match responsibility {
        "render" => "интерфейс",
        "validation" => "логика",
        "clipboard" => "интеграция с ОС",
        _ => "слой не определён",
    }
}

/// Задача 2. Тест по слою.
pub fn test_kind(layer: &str) -> &'static str {
    match layer {
        "logic" => "cargo test на ПК",
        "ui" => "kittest: headless-дерево виджетов",
        "hardware" => "руками: визуал и жесты",
        _ => "слой не описан",
    }
}

/// Задача 3. Плавность кадра.
pub fn frame_smooth(frame_ms: f64, budget_ms: f64) -> &'static str {
    if frame_ms <= budget_ms {
        "плавно"
    } else {
        "пропуск кадров"
    }
}

/// Задача 4. Вынос из кадра.
pub fn frame_safe(operation: &str) -> &'static str {
    match operation {
        "draw" => "в кадре: рисование состояния",
        "search" => "вне кадра: кеш и фоновая задача",
        "validate" => "вне кадра: логика",
        _ => "операция не описана",
    }
}

/// Задача 5 со звёздочкой. Бюджет кадра.
pub fn frame_budget(operations_ms: &[f64], budget_ms: f64) -> f64 {
    let total: f64 = operations_ms.iter().sum();
    total.min(budget_ms)
}

#[cfg(test)]
#[path = "../lesson_07_tests.rs"]
mod tests;
