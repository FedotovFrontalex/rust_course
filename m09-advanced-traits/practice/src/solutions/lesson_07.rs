//! Эталонные решения задач урока 9.7.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_07`.

use std::collections::{HashMap, HashSet};

/// Задача 1. `parse` даёт `Result`, `ok` — `Option`, `filter_map` пропускает `None`.
pub fn parse_all(lines: &[&str]) -> Vec<i32> {
    lines
        .iter()
        .filter_map(|line| line.parse::<i32>().ok())
        .collect()
}

/// Задача 2. Параметр `Q` выводится из типа ключа поиска.
pub fn lookup<'a>(table: &'a HashMap<String, i32>, key: &str) -> Option<&'a i32> {
    table.get(key)
}

/// Задача 3. Тип `B` подсказан возвращаемым типом функции.
pub fn to_set(words: Vec<String>) -> HashSet<String> {
    words.into_iter().collect()
}

/// Задача 4. `replace` возвращает прежнее значение слота.
pub fn swap_out(slot: &mut String, new: String) -> String {
    std::mem::replace(slot, new)
}

/// Задача 5 со звёздочкой.
pub fn windows_total(values: &[u32], size: usize) -> Vec<u32> {
    values
        .windows(size)
        .map(|window| window.iter().sum())
        .collect()
}

#[cfg(test)]
#[path = "../lesson_07_tests.rs"]
mod tests;
