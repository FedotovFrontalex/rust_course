//! Эталонные решения задач урока 2.3.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_03`.

/// Задача 1.
pub fn text_length(text: &String) -> usize {
    text.len()
}

/// Задача 2.
pub fn append_suffix(text: &mut String) {
    text.push_str("…");
}

/// Задача 3.
pub fn total_length(a: &String, b: &String) -> usize {
    a.len() + b.len()
}

/// Задача 4.
pub fn shift_left(values: &mut [i32; 4]) {
    let first = values[0];
    values[0] = values[1];
    values[1] = values[2];
    values[2] = values[3];
    values[3] = first;
}

/// Задача 5.
pub fn repeat_text(text: &String, times: usize) -> String {
    let mut result = String::new();
    for _ in 0..times {
        result.push_str(text);
    }
    result
}

#[cfg(test)]
#[path = "../lesson_03_tests.rs"]
mod tests;
