//! Задачи урока 18.5. «Настройка сборки».
//!
//! Проверка из папки `practice`: `cargo test lesson_05`.
//!
//! Описания профилей сборки — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Чтение профиля.
#[allow(unused_variables)]
pub fn opt_level_description(level: u8) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Сравнение профилей.
#[allow(unused_variables)]
pub fn profile_recommendation(debugging: bool, size_matters: bool) -> &'static str {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Профиль для тестов и продакшена.
#[allow(unused_variables)]
pub fn profile_for(env: &str) -> &'static str {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Стратегия паники.
#[allow(unused_variables)]
pub fn panic_strategy(catch_panics: bool) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Сравнение размеров бинарника.
#[allow(unused_variables)]
pub fn binary_size_comparison(symbols: bool, debuginfo: bool) -> usize {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_05_tests.rs"]
mod tests;
