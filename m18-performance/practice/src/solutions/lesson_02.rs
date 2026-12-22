//! Эталонные решения задач урока 18.2. «Профилирование».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_02`.

use std::collections::HashMap;

/// Задача 1. Подсчёт аллокаций строками.
pub fn count_string_allocs(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("строка {i}")).collect()
}

/// Задача 2. Переиспользование буфера.
pub fn build_output(n: usize) -> String {
    let mut result = String::with_capacity(n);
    for _ in 0..n {
        result.push_str("a");
    }
    result
}

/// Задача 3. Поиск в данных.
pub fn find_duplicates(data: &[u32]) -> Vec<u32> {
    let mut counts: HashMap<u32, usize> = HashMap::new();
    for value in data {
        *counts.entry(*value).or_insert(0) += 1;
    }
    let mut duplicates: Vec<u32> = counts
        .into_iter()
        .filter(|(_, count)| *count > 1)
        .map(|(value, _)| value)
        .collect();
    duplicates.sort_unstable();
    duplicates
}

/// Задача 4. Сортировка выбором.
pub fn selection_sort(data: &mut [u32]) {
    for slot in 0..data.len() {
        let mut min = slot;
        for candidate in slot + 1..data.len() {
            if data[candidate] < data[min] {
                min = candidate;
            }
        }
        data.swap(slot, min);
    }
}

/// Задача 5 со звёздочкой. Подсчёт байт для сериализации.
pub fn total_serialized_size(items: &[String]) -> usize {
    items.iter().map(|item| item.len() + 4).sum()
}

#[cfg(test)]
#[path = "../lesson_02_tests.rs"]
mod tests;
