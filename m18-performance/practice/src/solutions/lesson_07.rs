//! Эталонные решения задач урока 18.7. «Разбор случая».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_07`.

use std::collections::HashSet;

/// Задача 1. Подсчёт слов с префиксом.
pub fn count_prefixed(text: &str, prefix: &str) -> usize {
    text.split_whitespace()
        .filter(|word| word.starts_with(prefix))
        .count()
}

/// Задача 2. Быстрая версия с байтовым сравнением.
pub fn count_prefixed_fast(text: &str, prefix: &str) -> usize {
    let prefix_bytes = prefix.as_bytes();
    text.split_whitespace()
        .filter(|word| word.as_bytes().starts_with(prefix_bytes))
        .count()
}

/// Задача 3. Подсчёт уникальных слов.
pub fn count_unique(text: &str) -> usize {
    let words: HashSet<&str> = text.split_whitespace().collect();
    words.len()
}

/// Задача 4. Сравнение версий.
pub fn same_results(text: &str, prefix: &str) -> bool {
    count_prefixed(text, prefix) == count_prefixed_fast(text, prefix)
}

/// Задача 5 со звёздочкой. Быстрый поиск максимума по префиксу.
pub fn longest_prefixed<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    text.split_whitespace()
        .filter(|word| word.starts_with(prefix))
        .max_by_key(|word| word.len())
}

#[cfg(test)]
#[path = "../lesson_07_tests.rs"]
mod tests;
