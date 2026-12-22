//! Задачи урока 18.3. «Меньше аллокаций».
//!
//! Проверка из папки `practice`: `cargo test lesson_03`.
//!
//! Ёмкость, переиспользование буферов и дедупликация — без сети.
//! Задача 5 — со звёздочкой.

/// Задача 1. CSV из заголовков и строк.
#[allow(unused_variables)]
pub fn build_csv(headers: &[&str], rows: &[Vec<&str>]) -> String {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Повторяет паттерн `n` раз в одной строке.
#[allow(unused_variables)]
pub fn repeated(pattern: &str, n: usize) -> String {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Средняя точка между двумя точками.
#[allow(unused_variables)]
pub fn midpoint(a: &[f64], b: &[f64]) -> smallvec::SmallVec<[f64; 3]> {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Квадраты чётных элементов.
#[allow(unused_variables)]
pub fn even_squares(values: &[u32]) -> Vec<u32> {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Уникальные элементы в порядке первого появления.
#[allow(unused_variables)]
pub fn dedup_preserve_order(data: &[u32]) -> Vec<u32> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_03_tests.rs"]
mod tests;
