//! Эталонные решения задач урока 2.7.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_07`.

/// Задача 1.
pub fn move_then_use_fix(text: String) -> (String, usize) {
    let length = text.len();
    (text, length)
}

/// Задача 2.
pub fn append_twice(text: &mut String) {
    text.push('!');
    text.push('?');
}

/// Задача 3.
pub fn last_word<'a>(sentence: &'a str) -> &'a str {
    let mut last = "";
    for word in sentence.split_whitespace() {
        last = word;
    }
    last
}

/// Задача 4.
pub fn return_owned_not_reference(number: i32) -> String {
    format!("Код: {}", number)
}

#[cfg(test)]
#[path = "../lesson_07_tests.rs"]
mod tests;
