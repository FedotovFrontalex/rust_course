//! Эталонные решения практических задач экзамена по модулю 2.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.

/// Задача 1.
pub fn shout_and_count(text: String) -> (String, usize) {
    let loud = text.to_uppercase();
    let count = loud.chars().count();
    (loud, count)
}

/// Задача 2.
pub fn first_word_with<'a>(text: &'a str, prefix: &str) -> &'a str {
    for word in text.split_whitespace() {
        if word.starts_with(prefix) {
            return word;
        }
    }
    ""
}

/// Задача 3.
pub fn count_char(text: &str, character: char) -> usize {
    let mut count = 0;
    for current in text.chars() {
        if current == character {
            count = count + 1;
        }
    }
    count
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
