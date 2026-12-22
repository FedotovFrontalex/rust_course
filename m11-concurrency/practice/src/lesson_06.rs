//! Задачи урока 11.6. Примитивы синхронизации.
//!
//! Проверка из папки `practice`: `cargo test lesson_06`.

use std::cell::Cell;
use std::collections::{BTreeMap, VecDeque};
use std::sync::{Condvar, LazyLock, Mutex, OnceLock};
use std::time::Duration;

#[allow(dead_code)]
static SETTINGS: OnceLock<BTreeMap<String, String>> = OnceLock::new();

#[allow(dead_code)]
static PRIMES: LazyLock<Vec<u64>> = LazyLock::new(|| Vec::new());

thread_local! {
    #[allow(dead_code)]
    static CALLS: Cell<u32> = Cell::new(0);
}

/// Задача 1. Разбирает строки «ключ = значение» и сохраняет результат один раз.
#[allow(unused_variables)]
pub fn load_settings(text: &str) -> &'static BTreeMap<String, String> {
    // TODO: решите задачу 1
    todo!()
}

/// Задача 2. Простые числа меньше 100; вычисляются при первом обращении.
pub fn small_primes() -> &'static [u64] {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. Увеличивает счётчик текущего потока и возвращает новое значение.
pub fn note_call() -> u32 {
    // TODO: решите задачу 3
    todo!()
}

/// Задача 3. Возвращает счётчик текущего потока.
pub fn calls_here() -> u32 {
    // TODO: решите задачу 3
    todo!()
}

/// Задача 4. Запускает потоки с общим барьером и считает лидеров.
#[allow(unused_variables)]
pub fn start_together(count: usize) -> usize {
    // TODO: решите задачу 4
    todo!()
}

/// Задача 5 со звёздочкой. Очередь, в которой приём умеет ждать.
#[derive(Default)]
pub struct WaitingQueue<T> {
    #[allow(dead_code)]
    items: Mutex<VecDeque<T>>,
    #[allow(dead_code)]
    updated: Condvar,
}

impl<T> WaitingQueue<T> {
    /// Создаёт пустую очередь.
    pub fn new() -> Self {
        // TODO: решите задачу 5
        todo!()
    }

    /// Добавляет элемент и будит одного ждущего.
    #[allow(unused_variables)]
    pub fn push(&self, item: T) {
        // TODO: решите задачу 5
        todo!()
    }

    /// Ждёт элемент не дольше `timeout`.
    #[allow(unused_variables)]
    pub fn pop_waiting(&self, timeout: Duration) -> Option<T> {
        // TODO: решите задачу 5
        todo!()
    }

    /// Число элементов.
    pub fn len(&self) -> usize {
        // TODO: решите задачу 5
        todo!()
    }

    /// `true`, если очередь пуста.
    pub fn is_empty(&self) -> bool {
        // TODO: решите задачу 5
        todo!()
    }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_06_tests.rs"]
mod tests;
