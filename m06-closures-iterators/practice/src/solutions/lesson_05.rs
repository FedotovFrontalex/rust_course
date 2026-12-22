//! Эталонные решения задач урока 6.5.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_05`.

/// Задача 1.
pub fn squares(values: &[i32]) -> Vec<i32> {
    values.iter().map(|value| value * value).collect()
}

/// Задача 2.
pub fn average(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        None
    } else {
        let sum: f64 = values.iter().sum();
        Some(sum / values.len() as f64)
    }
}

/// Задача 3.
pub fn join(words: &[&str], separator: &str) -> String {
    words.iter().fold(String::new(), |acc, word| {
        if acc.is_empty() {
            (*word).to_string()
        } else {
            acc + separator + *word
        }
    })
}

/// Задача 4.
pub fn split_signs(values: &[i32]) -> (Vec<i32>, Vec<i32>) {
    values.iter().partition(|value| **value > 0)
}

/// Задача 5.
pub fn running_sums(values: &[i32]) -> Vec<i32> {
    values
        .iter()
        .scan(0, |total, value| {
            *total += value;
            Some(*total)
        })
        .collect()
}

#[cfg(test)]
#[path = "../lesson_05_tests.rs"]
mod tests;
