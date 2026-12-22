//! Эталонные решения задач урока 1.4.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_04`.

/// Задача 1.
pub fn double(n: i32) -> i32 {
    n * 2
}

/// Задача 2.
pub fn rectangle_area(width: u32, height: u32) -> u32 {
    width * height
}

/// Задача 3.
pub fn sum_first_two(numbers: &[i32]) -> i32 {
    numbers[0] + numbers[1]
}

/// Задача 4.
pub fn split_minutes(total_minutes: u32) -> (u32, u32) {
    let hours = total_minutes / 60;
    let minutes = total_minutes % 60;
    (hours, minutes)
}

/// Задача 5.
pub fn fix_half(n: f64) -> f64 {
    n / 2.0
}

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;
