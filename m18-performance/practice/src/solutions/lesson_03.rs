//! Эталонные решения задач урока 18.3. «Меньше аллокаций».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_03`.

use std::collections::HashSet;

use smallvec::SmallVec;

/// Задача 1. CSV из заголовков и строк.
pub fn build_csv(headers: &[&str], rows: &[Vec<&str>]) -> String {
    let capacity = headers.len() * 10 + rows.len() * 20;
    let mut result = String::with_capacity(capacity);
    result.push_str(&headers.join(","));
    result.push('\n');
    for row in rows {
        result.push_str(&row.join(","));
        result.push('\n');
    }
    result
}

/// Задача 2. Повторяет паттерн `n` раз в одной строке.
pub fn repeated(pattern: &str, n: usize) -> String {
    let mut result = String::with_capacity(pattern.len() * n);
    for _ in 0..n {
        result.push_str(pattern);
    }
    result
}

/// Задача 3. Средняя точка между двумя точками.
pub fn midpoint(a: &[f64], b: &[f64]) -> SmallVec<[f64; 3]> {
    let mut result = SmallVec::new();
    for (x, y) in a.iter().zip(b.iter()) {
        result.push((x + y) / 2.0);
    }
    result
}

/// Задача 4. Квадраты чётных элементов.
pub fn even_squares(values: &[u32]) -> Vec<u32> {
    let mut result = Vec::with_capacity(values.len() / 2);
    for value in values {
        if value % 2 == 0 {
            result.push(value * value);
        }
    }
    result
}

/// Задача 5 со звёздочкой. Уникальные элементы в порядке первого появления.
pub fn dedup_preserve_order(data: &[u32]) -> Vec<u32> {
    let mut seen = HashSet::with_capacity(data.len());
    let mut result = Vec::with_capacity(data.len());
    for value in data {
        if seen.insert(*value) {
            result.push(*value);
        }
    }
    result
}

#[cfg(test)]
#[path = "../lesson_03_tests.rs"]
mod tests;
