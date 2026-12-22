//! Эталонные решения задач урока 11.8.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_08`.

use std::ptr;
use std::sync::mpsc;
use std::sync::{Mutex, MutexGuard};
use std::thread;

/// Счёт с номером: номер задаёт порядок захвата блокировок.
pub struct Account {
    pub number: u64,
    pub balance: Mutex<u64>,
}

/// Задача 1. Обе ветки захватывают блокировки в порядке номеров счетов.
pub fn transfer(from: &Account, to: &Account, amount: u64) {
    if from.number < to.number {
        let mut source = from.balance.lock().unwrap();
        let mut target = to.balance.lock().unwrap();
        *source -= amount;
        *target += amount;
    } else {
        let mut target = to.balance.lock().unwrap();
        let mut source = from.balance.lock().unwrap();
        *source -= amount;
        *target += amount;
    }
}

/// Задача 2. Адреса мьютексов задают один и тот же порядок для всех потоков.
pub fn lock_pair<'a, T>(
    first: &'a Mutex<T>,
    second: &'a Mutex<T>,
) -> (MutexGuard<'a, T>, MutexGuard<'a, T>) {
    if ptr::from_ref(first).addr() < ptr::from_ref(second).addr() {
        (first.lock().unwrap(), second.lock().unwrap())
    } else {
        (second.lock().unwrap(), first.lock().unwrap())
    }
}

/// Задача 3. Локальные счётчики складываются после `join`.
pub fn count_occurrences(texts: &[String], needle: &str) -> usize {
    thread::scope(|scope| {
        let handles: Vec<_> = texts
            .iter()
            .map(|text| {
                scope.spawn(|| {
                    text.split_whitespace().filter(|word| *word == needle).count()
                })
            })
            .collect();

        handles.into_iter().map(|handle| handle.join().unwrap()).sum()
    })
}

/// Задача 4. Величина, обратная к доле последовательной части и параллельной доли на потоках.
pub fn amdahl(serial: f64, threads: u64) -> f64 {
    1.0 / (serial + (1.0 - serial) / threads as f64)
}

/// Задача 5 со звёздочкой. Канал с пределом ограничивает очередь результатов.
pub fn squares_bounded(numbers: Vec<u64>) -> Vec<u64> {
    let (sender, receiver) = mpsc::sync_channel::<(usize, u64)>(4);

    let handles: Vec<_> = numbers
        .into_iter()
        .enumerate()
        .map(|(index, number)| {
            let sender = sender.clone();
            thread::spawn(move || sender.send((index, number * number)).unwrap())
        })
        .collect();
    drop(sender);

    let count = handles.len();
    let mut squares = vec![0; count];
    for (index, square) in receiver.iter() {
        squares[index] = square;
    }

    for handle in handles {
        handle.join().unwrap();
    }
    squares
}

#[cfg(test)]
#[path = "../lesson_08_tests.rs"]
mod tests;
