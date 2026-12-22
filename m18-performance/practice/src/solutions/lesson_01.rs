//! Эталонные решения задач урока 18.1. «Измерение».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_01`.

/// Задача 1. Линейный поиск: номер первого вхождения.
pub fn linear_search(data: &[u32], needle: u32) -> Option<usize> {
    data.iter().position(|value| value == &needle)
}

/// Задача 2. Бинарный поиск в отсортированном списке.
pub fn binary_search(sorted: &[u32], needle: u32) -> Option<usize> {
    sorted.binary_search(&needle).ok()
}

/// Задача 3. Наибольший общий префикс двух строк.
pub fn common_prefix(a: &str, b: &str) -> String {
    a.chars()
        .zip(b.chars())
        .take_while(|(x, y)| x == y)
        .map(|(x, _)| x)
        .collect()
}

/// Задача 4. Сумма с насыщением при переполнении.
pub fn saturating_sum(values: &[u64]) -> u64 {
    values.iter().fold(0u64, |acc, value| acc.saturating_add(*value))
}

/// Задача 5 со звёздочкой. Число сравнений линейного поиска.
pub fn linear_comparisons(data: &[u32], needle: u32) -> usize {
    let mut comparisons = 0;
    for value in data {
        comparisons += 1;
        if *value == needle {
            return comparisons;
        }
    }
    comparisons
}

/// Задача 5 со звёздочкой. Число сравнений бинарного поиска.
pub fn binary_comparisons(sorted: &[u32], needle: u32) -> usize {
    let mut comparisons = 0;
    let mut low = 0;
    let mut high = sorted.len();
    while low < high {
        let mid = low + (high - low) / 2;
        comparisons += 1;
        if sorted[mid] == needle {
            return comparisons;
        }
        if sorted[mid] < needle {
            low = mid + 1;
        } else {
            high = mid;
        }
    }
    comparisons
}

#[cfg(test)]
#[path = "../lesson_01_tests.rs"]
mod tests;
