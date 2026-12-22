//! Эталонные решения задач урока 1.2.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_02`.

/// Задача 1.
pub fn minutes_to_hours(minutes: u32) -> u32 {
    minutes / 60
}

/// Задача 2.
pub fn leftover_minutes(minutes: u32) -> u32 {
    minutes % 60
}

/// Задача 3.
pub fn average_two() -> f64 {
    let first = 3;
    let second = 4;
    (first + second) as f64 / 2.0
}

/// Задача 4.
pub fn average_broken() -> f64 {
    let first = 3;
    let second = 4;
    let average = (first + second) as f64 / 2.0;
    average
}

/// Задача 5.
pub fn add_calories() -> u8 {
    let total: u8 = 250;
    total.saturating_add(20)
}

#[cfg(test)]
#[path = "../lesson_02_tests.rs"]
mod tests;
