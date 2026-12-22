//! Эталонные решения задач урока 2.8.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_08`.

use std::mem;

/// Задача 1.
pub fn own_and_trim(text: String) -> String {
    text.trim().to_string()
}

/// Задача 2.
pub fn swap_values(a: &mut String, b: &mut String) {
    mem::swap(a, b);
}

/// Задача 3.
pub fn take_and_replace(text: &mut String) -> String {
    mem::replace(text, String::from("пусто"))
}

/// Задача 4.
pub fn append_with_length(text: &mut String, suffix: &str) -> usize {
    text.push_str(suffix);
    text.len()
}

/// Задача 5.
pub fn merge(words: &[&str]) -> String {
    let mut size = 1;
    for word in words {
        size = size + word.len();
    }
    let mut result = String::with_capacity(size);
    let mut first = true;
    for word in words {
        if first {
            first = false;
        } else {
            result.push(' ');
        }
        result.push_str(word);
    }
    result
}

#[cfg(test)]
#[path = "../lesson_08_tests.rs"]
mod tests;
