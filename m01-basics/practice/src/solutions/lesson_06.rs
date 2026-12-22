//! Эталонные решения задач урока 1.6.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_06`.

/// Задача 1.
pub fn parse_number(text: &str) -> i32 {
    text.trim().parse().expect("Это не число")
}

/// Задача 2.
pub fn double_from_text(text: &str) -> i32 {
    let number: i32 = text.trim().parse().expect("Это не число");
    number * 2
}

/// Задача 3.
pub fn trimmed(text: &str) -> &str {
    text.trim()
}

/// Задача 4.
pub fn sum_from_text(first: &str, second: &str) -> i32 {
    let a: i32 = first.trim().parse().expect("Это не число");
    let b: i32 = second.trim().parse().expect("Это не число");
    a + b
}

/// Задача 5.
pub fn celsius_from_text(text: &str) -> f64 {
    let celsius: f64 = text.trim().parse().expect("Это не число");
    celsius * 9.0 / 5.0 + 32.0
}

#[cfg(test)]
#[path = "../lesson_06_tests.rs"]
mod tests;
