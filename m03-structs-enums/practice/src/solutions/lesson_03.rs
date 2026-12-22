//! Эталонные решения задач урока 3.3.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_03`.

/// Оценка за работу.
#[derive(Debug, PartialEq)]
pub enum Mark {
    /// Отлично: число баллов.
    Excellent(u8),
    Good,
    Satisfactory,
    /// Не зачтено: комментарий преподавателя.
    Fail(String),
}

/// Число часов по дням недели, начиная с понедельника.
pub const DAY_HOURS: [u32; 7] = [8, 8, 8, 7, 6, 0, 0];

/// Задача 1.
pub fn mark_from_score(score: u8) -> Mark {
    if score >= 95 {
        Mark::Excellent(score)
    } else if score >= 75 {
        Mark::Good
    } else if score >= 60 {
        Mark::Satisfactory
    } else {
        Mark::Fail(String::from("Пересдать"))
    }
}

/// Задача 2.
pub fn max_of(values: &[i32]) -> Option<i32> {
    if values.is_empty() {
        return None;
    }
    let mut best = values[0];
    for &value in values {
        if value > best {
            best = value;
        }
    }
    Some(best)
}

/// Задача 3.
pub fn hours_of(day: usize) -> Option<u32> {
    if day < DAY_HOURS.len() {
        Some(DAY_HOURS[day])
    } else {
        None
    }
}

/// Задача 4.
pub fn count_excellent(marks: &[Mark], score: u8) -> usize {
    let mut count = 0;
    for mark in marks {
        if *mark == Mark::Excellent(score) {
            count = count + 1;
        }
    }
    count
}

/// Задача 5.
pub fn find_word(text: &str, word: &str) -> Option<usize> {
    let mut position = 0;
    for candidate in text.split_whitespace() {
        position = position + 1;
        if candidate == word {
            return Some(position);
        }
    }
    None
}

#[cfg(test)]
#[path = "../lesson_03_tests.rs"]
mod tests;
