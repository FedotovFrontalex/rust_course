//! Эталонные решения задач урока 11.7.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_07`.

use rayon::prelude::*;

/// Задача 1.
pub fn total_length(texts: &[String]) -> usize {
    texts.par_iter().map(|text| text.chars().count()).sum()
}

/// Задача 2. `collect` сохраняет порядок элементов.
pub fn upper_all(words: Vec<String>) -> Vec<String> {
    words.into_par_iter().map(|word| word.to_uppercase()).collect()
}

/// Задача 3.
pub fn longest_word<'a>(words: &'a [&'a str]) -> Option<&'a str> {
    words.par_iter().max_by_key(|word| word.chars().count()).copied()
}

/// Задача 4.
pub fn long_lines(text: &str, minimum: usize) -> usize {
    text.par_lines()
        .filter(|line| line.chars().count() >= minimum)
        .count()
}

/// Задача 5 со звёздочкой. Параллельная сортировка на месте.
pub fn sort_by_score(players: Vec<(String, u64)>) -> Vec<(String, u64)> {
    let mut players = players;
    players.par_sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    players
}

#[cfg(test)]
#[path = "../lesson_07_tests.rs"]
mod tests;
