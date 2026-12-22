//! Эталонные решения задач урока 4.1.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_01`.

/// Задача 1.
pub fn build_vector(values: &[i32]) -> Vec<i32> {
    let mut result = Vec::new();
    for &value in values {
        result.push(value);
    }
    result
}

/// Задача 2.
pub fn evens(values: &[i32]) -> Vec<i32> {
    let mut result = Vec::new();
    for &value in values {
        if value % 2 == 0 {
            result.push(value);
        }
    }
    result
}

/// Задача 3.
pub fn double_all(values: &mut Vec<i32>) {
    for value in values {
        *value = *value * 2;
    }
}

/// Задача 4.
pub fn last(values: &[i32]) -> Option<i32> {
    if values.is_empty() {
        None
    } else {
        Some(values[values.len() - 1])
    }
}

/// Задача 5.
pub fn rotate_left(values: &mut Vec<i32>) {
    if values.len() > 1 {
        let first = values.remove(0);
        values.push(first);
    }
}

#[cfg(test)]
#[path = "../lesson_01_tests.rs"]
mod tests;
