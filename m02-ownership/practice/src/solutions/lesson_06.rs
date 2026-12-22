//! Эталонные решения задач урока 2.6.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_06`.

/// Задача 1.
pub fn char_count(text: &str) -> usize {
    text.chars().count()
}

/// Задача 2.
pub fn shout(text: &str) -> String {
    format!("{}!", text.to_uppercase())
}

/// Задача 3.
pub fn word_count(text: &str) -> usize {
    let mut count = 0;
    for _ in text.split_whitespace() {
        count = count + 1;
    }
    count
}

/// Задача 4.
pub fn replace_spaces(text: &str) -> String {
    let mut result = String::new();
    for character in text.chars() {
        if character == ' ' {
            result.push('_');
        } else {
            result.push(character);
        }
    }
    result
}

/// Задача 5.
pub fn count_vowels(text: &str) -> usize {
    let vowels = "аеёиоуыэюяaeiou";
    let mut count = 0;
    for character in text.to_lowercase().chars() {
        if vowels.contains(character) {
            count = count + 1;
        }
    }
    count
}

#[cfg(test)]
#[path = "../lesson_06_tests.rs"]
mod tests;
