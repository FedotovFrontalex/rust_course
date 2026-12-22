//! Задачи урока 18.1. «Измерение».
//!
//! Проверка из папки `practice`: `cargo test lesson_01`.
//!
//! Алгоритмы поиска и суммы — без сети, без базы. Задача 5 — со звёздочкой.

/// Задача 1. Линейный поиск: номер первого вхождения.
#[allow(unused_variables)]
pub fn linear_search(data: &[u32], needle: u32) -> Option<usize> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Бинарный поиск в отсортированном списке.
#[allow(unused_variables)]
pub fn binary_search(sorted: &[u32], needle: u32) -> Option<usize> {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Наибольший общий префикс двух строк.
#[allow(unused_variables)]
pub fn common_prefix(a: &str, b: &str) -> String {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Сумма с насыщением при переполнении.
#[allow(unused_variables)]
pub fn saturating_sum(values: &[u64]) -> u64 {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Число сравнений линейного поиска.
#[allow(unused_variables)]
pub fn linear_comparisons(data: &[u32], needle: u32) -> usize {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

/// Задача 5 со звёздочкой. Число сравнений бинарного поиска.
#[allow(unused_variables)]
pub fn binary_comparisons(sorted: &[u32], needle: u32) -> usize {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_01_tests.rs"]
mod tests;
