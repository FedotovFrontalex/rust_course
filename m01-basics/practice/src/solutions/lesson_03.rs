//! Эталонные решения задач урока 1.3.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_03`.

/// Задача 1.
pub fn second(days: [u32; 7]) -> u32 {
    days[1]
}

/// Задача 2.
pub fn set_third() -> [i32; 3] {
    let mut values = [1, 2, 3];
    values[2] = 10;
    values
}

/// Задача 3.
pub fn middle(week: [u32; 7]) -> usize {
    let slice = &week[1..6];
    slice.len()
}

/// Задача 4.
pub fn swap_coordinates() -> (i32, i32) {
    let point = (10, 20);
    (point.1, point.0)
}

/// Задача 5.
pub fn last_index(length: u32) -> u32 {
    length - 1
}

#[cfg(test)]
#[path = "../lesson_03_tests.rs"]
mod tests;
