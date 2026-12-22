//! Эталонные решения задач урока 4.3.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_03`.

/// Задача 1.
pub fn parse_all(line: &str) -> Option<Vec<i32>> {
    let mut numbers = Vec::new();
    for word in line.split_whitespace() {
        if let Ok(number) = word.parse::<i32>() {
            numbers.push(number);
        } else {
            return None;
        }
    }
    Some(numbers)
}

/// Задача 2.
pub fn normalize_spaces(text: &str) -> String {
    let mut words = Vec::new();
    for word in text.split_whitespace() {
        words.push(word);
    }
    words.join(" ")
}

/// Задача 3.
pub fn short_name(path: &str) -> Option<&str> {
    let mut name = "";
    for part in path.split('/') {
        name = part;
    }
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

/// Задача 4.
pub fn clean_line(text: &str) -> Option<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Задача 5.
pub fn parse_name_age(text: &str) -> Option<(String, i32)> {
    let Some((name, age)) = text.trim().split_once(' ') else {
        return None;
    };
    let Ok(age) = age.parse::<i32>() else {
        return None;
    };
    Some((name.to_string(), age))
}

#[cfg(test)]
#[path = "../lesson_03_tests.rs"]
mod tests;
