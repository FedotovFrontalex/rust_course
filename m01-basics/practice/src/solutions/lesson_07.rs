//! Эталонные решения задач урока 1.7.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_07`.

/// Задача 1.
pub fn greeting(name: &str) -> String {
    format!("Привет, {name}!")
}

/// Задача 2.
pub fn price_label(amount: f64) -> String {
    format!("{amount:.2} руб.")
}

/// Задача 3.
pub fn padded(number: u32) -> String {
    format!("{number:>4}")
}

/// Задача 4.
pub fn binary(number: u8) -> String {
    format!("{number:b}")
}

#[cfg(test)]
#[path = "../lesson_07_tests.rs"]
mod tests;
