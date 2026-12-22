//! Эталонные решения задач урока 4.4.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_04`.

/// Задача 1.
pub fn must_positive(number: i32) -> i32 {
    assert!(number > 0, "ожидалось положительное число, получено {}", number);
    number
}

/// Задача 2.
pub fn must_have(value: Option<i32>) -> i32 {
    match value {
        Some(number) => number,
        None => panic!("значение отсутствует"),
    }
}

/// Задача 3.
pub fn element_at(values: &[i32], index: usize) -> i32 {
    if index >= values.len() {
        panic!("нет элемента с индексом {}", index);
    }
    values[index]
}

/// Задача 4.
pub fn half_even(number: i32) -> i32 {
    if number % 2 != 0 {
        panic!("число {} нечётное", number);
    }
    number / 2
}

/// Задача 5.
pub fn must_parse(text: &str) -> i32 {
    match text.parse::<i32>() {
        Ok(number) => number,
        Err(_) => panic!("не число: «{}»", text),
    }
}

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;
