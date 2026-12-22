//! Эталонные решения задач урока 1.8.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_08`.

/// Переводит минуты в количество полных часов.
pub fn hours(minutes: u32) -> u32 {
    minutes / 60
}

/// Возвращает среднее арифметическое двух целых чисел.
pub fn average(first: i32, second: i32) -> i32 {
    (first + second) / 2
}

/// Возвращает половину числа.
pub fn half(n: f64) -> f64 {
    n / 2.0
}

#[cfg(test)]
#[path = "../lesson_08_tests.rs"]
mod tests;
