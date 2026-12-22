//! Эталонные решения задач урока 2.4.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_04`.

/// Задача 1.
pub fn count_positive(values: &[i32]) -> usize {
    let mut count = 0;
    for &value in values {
        if value > 0 {
            count = count + 1;
        }
    }
    count
}

/// Задача 2.
pub fn tail(values: &[i32]) -> &[i32] {
    if values.is_empty() {
        values
    } else {
        &values[1..]
    }
}

/// Задача 3.
pub fn starts_with_hello(text: &str) -> bool {
    text.starts_with("hello")
}

/// Задача 4.
pub fn middle_part(text: &str, start: usize, end: usize) -> &str {
    &text[start..end]
}

/// Задача 5.
pub fn longest_word(sentence: &str) -> &str {
    let mut longest = "";
    for word in sentence.split_whitespace() {
        if word.chars().count() > longest.chars().count() {
            longest = word;
        }
    }
    longest
}

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;
