//! Задачи урока 11.8. Проектирование.
//!
//! Проверка из папки `practice`: `cargo test lesson_08`.
//! Зависший тест — почти наверняка взаимная блокировка: ищите порядок захвата.

use std::sync::{Mutex, MutexGuard};

/// Счёт с номером: номер задаёт порядок захвата блокировок.
pub struct Account {
    pub number: u64,
    pub balance: Mutex<u64>,
}

/// Задача 1. Переводит сумму, захватывая блокировки счетов в порядке номеров.
#[allow(unused_variables)]
pub fn transfer(from: &Account, to: &Account, amount: u64) {
    // TODO: решите задачу 1
    todo!()
}

/// Задача 2. Захватывает два мьютекса в порядке их адресов и возвращает обе охраны.
#[allow(unused_variables)]
pub fn lock_pair<'a, T>(
    first: &'a Mutex<T>,
    second: &'a Mutex<T>,
) -> (MutexGuard<'a, T>, MutexGuard<'a, T>) {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. Число вхождений слова; каждый текст обрабатывает свой поток.
#[allow(unused_variables)]
pub fn count_occurrences(texts: &[String], needle: &str) -> usize {
    // TODO: решите задачу 3
    todo!()
}

/// Задача 4. Предел ускорения по Амдалу.
#[allow(unused_variables)]
pub fn amdahl(serial: f64, threads: u64) -> f64 {
    // TODO: решите задачу 4
    todo!()
}

/// Задача 5 со звёздочкой. Квадраты через канал с пределом; порядок — по индексу.
#[allow(unused_variables)]
pub fn squares_bounded(numbers: Vec<u64>) -> Vec<u64> {
    // TODO: решите задачу 5
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_08_tests.rs"]
mod tests;
