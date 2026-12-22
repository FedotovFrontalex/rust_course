//! Эталонные решения задач урока 4.2.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_02`.

use std::collections::{HashMap, HashSet};

/// Задача 1.
pub fn from_pairs(pairs: &[(&str, i32)]) -> HashMap<String, i32> {
    let mut map = HashMap::new();
    for &(name, value) in pairs {
        map.insert(String::from(name), value);
    }
    map
}

/// Задача 2.
pub fn unique_words(text: &str) -> HashSet<String> {
    let mut words = HashSet::new();
    for word in text.split_whitespace() {
        words.insert(word.to_string());
    }
    words
}

/// Задача 3.
pub fn age_of(ages: &HashMap<String, u8>, name: &str) -> Option<u8> {
    match ages.get(name) {
        Some(age) => Some(*age),
        None => None,
    }
}

/// Задача 4.
pub fn bump(counts: &mut HashMap<String, i32>, key: &str) {
    let count = counts.entry(String::from(key)).or_insert(0);
    *count += 1;
}

/// Задача 5.
pub fn common(first: &HashSet<i32>, second: &HashSet<i32>) -> HashSet<i32> {
    let mut shared = HashSet::new();
    for &value in first {
        if second.contains(&value) {
            shared.insert(value);
        }
    }
    shared
}

#[cfg(test)]
#[path = "../lesson_02_tests.rs"]
mod tests;
