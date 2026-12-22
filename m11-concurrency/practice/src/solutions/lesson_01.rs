//! Эталонные решения задач урока 11.1.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_01`.

use std::sync::Arc;
use std::thread;

/// Задача 1. Дескриптор одного потока; `join` отдаёт результат замыкания.
pub fn in_thread<T: Send + 'static>(job: impl FnOnce() -> T + Send + 'static) -> T {
    thread::spawn(job).join().expect("поток паниковал")
}

/// Задача 2. Дескрипторы собираются в порядке запуска — в нём же и результаты.
pub fn run_all<T: Send + 'static>(jobs: Vec<Box<dyn FnOnce() -> T + Send>>) -> Vec<T> {
    let handles: Vec<_> = jobs
        .into_iter()
        .map(|job| thread::spawn(move || job()))
        .collect();

    handles
        .into_iter()
        .map(|handle| handle.join().expect("поток паниковал"))
        .collect()
}

/// Задача 3. Каждый текст переезжает в свой поток с помощью `move`.
pub fn count_words(texts: Vec<String>) -> Vec<usize> {
    let handles: Vec<_> = texts
        .into_iter()
        .map(|text| thread::spawn(move || text.split_whitespace().count()))
        .collect();

    handles
        .into_iter()
        .map(|handle| handle.join().expect("поток паниковал"))
        .collect()
}

/// Задача 4. Половины суммируются в двух потоках, результаты складываются.
pub fn sum_in_two_halves(numbers: Vec<u64>) -> u64 {
    let mut numbers = numbers;
    let second = numbers.split_off(numbers.len() / 2);

    let first_half = thread::spawn(move || numbers.iter().sum::<u64>());
    let second_half = thread::spawn(move || second.iter().sum::<u64>());

    first_half.join().expect("поток паниковал")
        + second_half.join().expect("поток паниковал")
}

/// Задача 5 со звёздочкой. Общая функция живёт в `Arc`: по клону на поток.
pub fn parallel_map<T, U, F>(items: Vec<T>, transform: F) -> Vec<U>
where
    T: Send + 'static,
    U: Send + 'static,
    F: Fn(T) -> U + Send + Sync + 'static,
{
    let transform = Arc::new(transform);

    let handles: Vec<_> = items
        .into_iter()
        .map(|item| {
            let transform = Arc::clone(&transform);
            thread::spawn(move || (*transform)(item))
        })
        .collect();

    handles
        .into_iter()
        .map(|handle| handle.join().expect("поток паниковал"))
        .collect()
}

#[cfg(test)]
#[path = "../lesson_01_tests.rs"]
mod tests;
