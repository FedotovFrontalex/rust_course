//! Задачи урока 18.4. «Быстрее вычисления».
//!
//! Проверка из папки `practice`: `cargo test lesson_04`.
//!
//! Итераторы и проверки границ — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Сумма чётных элементов через итератор.
#[allow(unused_variables)]
pub fn sum_even(data: &[u32]) -> u32 {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Максимальная разница.
#[allow(unused_variables)]
pub fn max_difference(data: &[i64]) -> i64 {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Поиск первого повторения.
#[allow(unused_variables)]
pub fn first_duplicate(data: &[u32]) -> Option<u32> {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Разворот числа.
#[allow(unused_variables)]
pub fn reverse_digits(n: u32) -> u32 {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Цикл с индексом.
#[allow(unused_variables)]
pub fn sum_with_loop(data: &[u64]) -> u64 {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

/// Задача 5 со звёздочкой. Итератор.
#[allow(unused_variables)]
pub fn sum_with_iter(data: &[u64]) -> u64 {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_04_tests.rs"]
mod tests;
