//! Эталонные решения задач урока 14.6. Качество макросов.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_06`.
//!
//! Решения задач 1–3 лежат в крейте `m14_derive` — файл `derive/src/solutions.rs`.

/// Задача 4. Ограничивает значение диапазоном.
pub fn clamp<T: Ord>(value: T, low: T, high: T) -> T {
    if value < low {
        low
    } else if value > high {
        high
    } else {
        value
    }
}

#[cfg(test)]
#[path = "../lesson_06_tests.rs"]
mod tests;
