//! Эталонные решения задач урока 18.5. «Настройка сборки».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_05`.

/// Задача 1. Чтение профиля.
pub fn opt_level_description(level: u8) -> &'static str {
    match level {
        0 => "без оптимизаций",
        1 => "базовая оптимизация",
        2 => "стандартная оптимизация",
        3 => "максимальная оптимизация",
        _ => "неизвестный уровень",
    }
}

/// Задача 2. Сравнение профилей.
pub fn profile_recommendation(debugging: bool, size_matters: bool) -> &'static str {
    match (debugging, size_matters) {
        (true, _) => "lto = off",
        (false, true) => "opt-level = s",
        (false, false) => "lto = fat",
    }
}

/// Задача 3. Профиль для тестов и продакшена.
pub fn profile_for(env: &str) -> &'static str {
    match env {
        "разработка" => "opt-level = 0, lto = off",
        "тестирование" => "opt-level = 1",
        "продакшен" => "opt-level = 3, lto = fat, codegen-units = 1",
        _ => "неизвестная среда",
    }
}

/// Задача 4. Стратегия паники.
pub fn panic_strategy(catch_panics: bool) -> &'static str {
    if catch_panics {
        "panic = \"unwind\""
    } else {
        "panic = \"abort\""
    }
}

/// Задача 5 со звёздочкой. Сравнение размеров бинарника.
pub fn binary_size_comparison(symbols: bool, debuginfo: bool) -> usize {
    let mut base = 1000;
    if !symbols {
        base += 500;
    }
    if !debuginfo {
        base += 2000;
    }
    base
}

#[cfg(test)]
#[path = "../lesson_05_tests.rs"]
mod tests;
