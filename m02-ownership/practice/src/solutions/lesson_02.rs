//! Эталонные решения задач урока 2.2.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_02`.

/// Задача 1.
pub fn add_exclamation(mut text: String) -> String {
    text.push('!');
    text
}

/// Задача 2.
pub fn moved_owner() -> String {
    let text = String::from("Владелец");
    embolden(text)
}

/// Оборачивает строку в звёздочки.
fn embolden(value: String) -> String {
    format!("*{}*", value)
}

/// Задача 3.
pub fn keep_lengths(a: String, b: String) -> usize {
    a.len() + b.len()
}

/// Задача 4.
pub fn shout_clone(text: String) -> (String, String) {
    let mut loud = text.clone();
    loud.push('!');
    (text, loud)
}

/// Задача 5.
pub fn first_and_copy(values: [i32; 4]) -> ([i32; 4], i32) {
    let mut changed = values;
    changed[0] = 0;
    (changed, values[0])
}

#[cfg(test)]
#[path = "../lesson_02_tests.rs"]
mod tests;
