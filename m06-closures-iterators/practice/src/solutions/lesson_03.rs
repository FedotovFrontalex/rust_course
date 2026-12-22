//! Эталонные решения задач урока 6.3.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_03`.

/// Задача 1.
pub fn sum_all(values: &[i32]) -> i32 {
    let mut total = 0;
    for value in values.iter() {
        total += value;
    }
    total
}

/// Задача 2.
pub fn double_all(values: &mut [i32]) {
    for value in values.iter_mut() {
        *value *= 2;
    }
}

/// Задача 3.
pub fn count_words(text: &str) -> usize {
    let mut count = 0;
    for _word in text.split_whitespace() {
        count += 1;
    }
    count
}

/// Задача 4.
pub fn longest_line(text: &str) -> Option<String> {
    let mut best: Option<&str> = None;
    for line in text.lines() {
        let not_longer = match best {
            Some(current) => line.len() <= current.len(),
            None => false,
        };
        if !not_longer {
            best = Some(line);
        }
    }
    best.map(|line| line.to_string())
}

/// Задача 5.
pub fn count_until(mut items: impl Iterator<Item = i32>, stop: i32) -> usize {
    let mut count = 0;
    while let Some(value) = items.next() {
        if value == stop {
            break;
        }
        count += 1;
    }
    count
}

#[cfg(test)]
#[path = "../lesson_03_tests.rs"]
mod tests;
