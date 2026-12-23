//! Эталонные решения задач урока 1.1.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_01`.

/// Количество минут в одном часу.
pub const MINUTES_PER_HOUR: u32 = 60;

/// Задача 1.
pub fn make_ten() -> i32 {
    let mut value = 5;
    value = value + 5;
    value
}

/// Задача 2.
pub fn with_shadowing() -> i32 {
    let x = 5;
    let x = x + 1;
    let x = x * 2;
    x
}

/// Задача 3.
pub fn minutes_in(hours: u32) -> u32 {
    let minutes = hours * MINUTES_PER_HOUR;
    minutes
}

/// Задача 4.
pub fn swap() -> i32 {
    let mut a = 1;
    let mut b = 2;
    let temporary = a;
    a = b;
    b = temporary;
    a * 10 + b
}

#[cfg(test)]
#[path = "../lesson_01_tests.rs"]
mod tests;
