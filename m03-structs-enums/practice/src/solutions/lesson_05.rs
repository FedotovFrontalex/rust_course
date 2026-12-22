//! Эталонные решения задач урока 3.5.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_05`.

/// Точка на плоскости.
#[derive(Debug)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

/// Задача 1.
pub fn axis_name(point: &Point) -> &'static str {
    match point {
        Point { x: 0, y: 0 } => "центр",
        Point { x: 0, .. } => "ось Y",
        Point { y: 0, .. } => "ось X",
        Point { .. } => "между осями",
    }
}

/// Задача 2.
pub fn sign_class(number: i32) -> &'static str {
    match number {
        n if n < 0 => "минус",
        0 => "ноль",
        n if n % 2 == 0 => "чётный плюс",
        _ => "нечётный плюс",
    }
}

/// Задача 3.
pub fn is_agreement(command: &str) -> bool {
    matches!(command, "да" | "yes" | "y")
}

/// Задача 4.
pub fn double_positive(value: Option<i32>) -> Option<i32> {
    let Some(number) = value else {
        return None;
    };
    if number > 0 {
        Some(number * 2)
    } else {
        Some(number)
    }
}

/// Задача 5.
pub fn reverse(text: &str) -> String {
    let mut source = text.to_string();
    let mut result = String::new();
    while let Some(character) = source.pop() {
        result.push(character);
    }
    result
}

#[cfg(test)]
#[path = "../lesson_05_tests.rs"]
mod tests;
