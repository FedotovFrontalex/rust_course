//! Эталонные решения задач урока 11.6.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_06`.

use std::cell::Cell;
use std::collections::{BTreeMap, VecDeque};
use std::sync::mpsc;
use std::sync::{Arc, Barrier, Condvar, LazyLock, Mutex, OnceLock};
use std::thread;
use std::time::Duration;

static SETTINGS: OnceLock<BTreeMap<String, String>> = OnceLock::new();

static PRIMES: LazyLock<Vec<u64>> = LazyLock::new(|| {
    (2..100)
        .filter(|number| !(2..*number).any(|divisor| number % divisor == 0))
        .collect()
});

thread_local! {
    static CALLS: Cell<u32> = Cell::new(0);
}

/// Задача 1. Первый вызок разбирает текст, остальные получают готовую карту.
pub fn load_settings(text: &str) -> &'static BTreeMap<String, String> {
    SETTINGS.get_or_init(|| {
        text.lines()
            .filter_map(|line| line.split_once('='))
            .map(|(key, value)| (key.trim().to_string(), value.trim().to_string()))
            .collect()
    })
}

/// Задача 2. Числа вычисляются один раз — при первом обращении.
pub fn small_primes() -> &'static [u64] {
    &PRIMES[..]
}

/// Задача 3. Счётчик у каждого потока свой.
pub fn note_call() -> u32 {
    CALLS.with(|calls| {
        calls.set(calls.get() + 1);
        calls.get()
    })
}

/// Задача 3. Значение счётчика текущего потока.
pub fn calls_here() -> u32 {
    CALLS.with(|calls| calls.get())
}

/// Задача 4. Лидер барьера ровно один — сколько бы потоков ни ждало.
pub fn start_together(count: usize) -> usize {
    let start = Arc::new(Barrier::new(count));
    let (sender, receiver) = mpsc::channel();

    let handles: Vec<_> = (0..count)
        .map(|_| {
            let start = Arc::clone(&start);
            let sender = sender.clone();
            thread::spawn(move || sender.send(start.wait().is_leader()).unwrap())
        })
        .collect();

    drop(sender);
    let leaders = receiver.iter().filter(|is_leader| *is_leader).count();

    for handle in handles {
        handle.join().unwrap();
    }
    leaders
}

/// Задача 5 со звёздочкой. Очередь с условной переменной.
pub struct WaitingQueue<T> {
    items: Mutex<VecDeque<T>>,
    updated: Condvar,
}

impl<T> Default for WaitingQueue<T> {
    fn default() -> Self {
        WaitingQueue {
            items: Mutex::new(VecDeque::new()),
            updated: Condvar::new(),
        }
    }
}

impl<T> WaitingQueue<T> {
    /// Создаёт пустую очередь.
    pub fn new() -> Self {
        WaitingQueue::default()
    }

    /// Добавляет элемент и будит одного ждущего.
    pub fn push(&self, item: T) {
        self.items.lock().unwrap().push_back(item);
        self.updated.notify_one();
    }

    /// Ждёт элемент не дольше `timeout`.
    pub fn pop_waiting(&self, timeout: Duration) -> Option<T> {
        let (mut items, _) = self
            .updated
            .wait_timeout_while(self.items.lock().unwrap(), timeout, |items| {
                items.is_empty()
            })
            .unwrap();
        items.pop_front()
    }

    /// Число элементов.
    pub fn len(&self) -> usize {
        self.items.lock().unwrap().len()
    }

    /// `true`, если очередь пуста.
    pub fn is_empty(&self) -> bool {
        self.items.lock().unwrap().is_empty()
    }
}

#[cfg(test)]
#[path = "../lesson_06_tests.rs"]
mod tests;
