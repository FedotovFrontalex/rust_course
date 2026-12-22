//! Эталонные решения задач урока 2.5.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_05`.

/// Задача 1.
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.chars().count() >= b.chars().count() {
        a
    } else {
        b
    }
}

/// Задача 2.
pub fn shortest<'a>(a: &'a [i32], b: &'a [i32]) -> &'a [i32] {
    if a.len() <= b.len() {
        a
    } else {
        b
    }
}

/// Задача 3.
pub fn prefix<'a>(text: &'a str, n: usize) -> &'a str {
    &text[..n]
}

/// Задача 4.
pub fn status_name(code: u32) -> &'static str {
    if code == 0 {
        "Успех"
    } else if code == 1 {
        "Предупреждение"
    } else {
        "Ошибка"
    }
}

/// Задача 5.
pub fn longest_of_three<'a>(a: &'a str, b: &'a str, c: &'a str) -> &'a str {
    longest(a, longest(b, c))
}

#[cfg(test)]
#[path = "../lesson_05_tests.rs"]
mod tests;
