//! Эталонные решения задач урока 18.4. «Быстрее вычисления».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_04`.

use std::collections::HashSet;

/// Задача 1. Сумма чётных элементов через итератор.
pub fn sum_even(data: &[u32]) -> u32 {
    data.iter().filter(|&&value| value % 2 == 0).sum()
}

/// Задача 2. Максимальная разница.
pub fn max_difference(data: &[i64]) -> i64 {
    match (data.iter().max(), data.iter().min()) {
        (Some(max), Some(min)) => max - min,
        _ => 0,
    }
}

/// Задача 3. Поиск первого повторения.
pub fn first_duplicate(data: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    for value in data {
        if !seen.insert(*value) {
            return Some(*value);
        }
    }
    None
}

/// Задача 4. Разворот числа.
pub fn reverse_digits(mut n: u32) -> u32 {
    let mut result = 0;
    while n > 0 {
        result = result * 10 + n % 10;
        n /= 10;
    }
    result
}

/// Задача 5 со звёздочкой. Цикл с индексом.
pub fn sum_with_loop(data: &[u64]) -> u64 {
    let mut total = 0;
    for i in 0..data.len() {
        total += data[i];
    }
    total
}

/// Задача 5 со звёздочкой. Итератор.
pub fn sum_with_iter(data: &[u64]) -> u64 {
    data.iter().sum()
}

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;
