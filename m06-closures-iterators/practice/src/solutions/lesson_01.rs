//! Эталонные решения задач урока 6.1.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_01`.

/// Задача 1.
pub fn scaled(values: &[i32], factor: i32) -> Vec<i32> {
    let scale = |value| value * factor;
    let mut result = Vec::new();
    for value in values {
        result.push(scale(*value));
    }
    result
}

/// Задача 2.
pub fn count_calls(times: usize) -> usize {
    let mut calls = 0;
    let mut tick = || calls += 1;
    for _ in 0..times {
        tick();
    }
    calls
}

/// Задача 3.
pub fn sort_by_length(words: &mut [String]) {
    words.sort_by_key(|word| word.len());
}

/// Задача 4.
pub fn sort_even_first(numbers: &mut [i32]) {
    numbers.sort_by_key(|value| value % 2 != 0);
}

/// Задача 5.
pub fn make_prefixer(prefix: String) -> impl Fn(&str) -> String {
    move |text| format!("{}{}", prefix, text)
}

#[cfg(test)]
#[path = "../lesson_01_tests.rs"]
mod tests;
