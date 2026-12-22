//! Эталонные решения задач урока 6.4.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_04`.

/// Задача 1.
pub fn lengths(words: &[String]) -> Vec<usize> {
    let mut result = Vec::new();
    for length in words.iter().map(|word| word.chars().count()) {
        result.push(length);
    }
    result
}

/// Задача 2.
pub fn evens(values: &[i32]) -> Vec<i32> {
    let mut result = Vec::new();
    for value in values.iter().filter(|value| *value % 2 == 0) {
        result.push(*value);
    }
    result
}

/// Задача 3.
pub fn parse_numbers(text: &str) -> Vec<i32> {
    let mut result = Vec::new();
    let numbers = text
        .split_whitespace()
        .filter_map(|word| word.parse::<i32>().ok());
    for number in numbers {
        result.push(number);
    }
    result
}

/// Задача 4.
pub fn split_all(texts: &[String], separator: char) -> Vec<String> {
    let mut result = Vec::new();
    for piece in texts.iter().flat_map(|text| text.split(separator)) {
        result.push(piece.to_string());
    }
    result
}

/// Задача 5.
pub fn lines_with(text: &str, keyword: &str) -> Vec<String> {
    let mut result = Vec::new();
    let found = text
        .lines()
        .enumerate()
        .filter(|(_, line)| line.contains(keyword))
        .map(|(index, line)| format!("{}: {}", index + 1, line));
    for line in found {
        result.push(line);
    }
    result
}

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;
