//! Задачи урока 11.4. Общее состояние.
//!
//! Проверка из папки `practice`: `cargo test lesson_04`.

use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, RwLock};

/// Задача 1. Счётчик, которым пользуются несколько потоков.
#[derive(Default)]
pub struct Counter {
    #[allow(dead_code)]
    count: Mutex<u64>,
}

impl Counter {
    /// Создаёт счётчик с нулём.
    pub fn new() -> Self {
        // TODO: решите задачу 1
        todo!()
    }

    /// Увеличивает счётчик на единицу.
    pub fn click(&self) {
        // TODO: решите задачу 1
        todo!()
    }

    /// Возвращает текущее значение.
    pub fn get(&self) -> u64 {
        // TODO: решите задачу 1
        todo!()
    }
}

/// Задача 2. Очередь, общая для нескольких потоков.
#[derive(Default)]
pub struct Queue {
    #[allow(dead_code)]
    items: Mutex<VecDeque<String>>,
}

impl Queue {
    /// Создаёт пустую очередь.
    pub fn new() -> Self {
        // TODO: решите задачу 2
        todo!()
    }

    /// Добавляет элемент в конец.
    #[allow(unused_variables)]
    pub fn push(&self, item: String) {
        // TODO: решите задачу 2
        todo!()
    }

    /// Убирает элемент из начала; `None`, если очередь пуста.
    pub fn pop(&self) -> Option<String> {
        // TODO: решите задачу 2
        todo!()
    }

    /// Число элементов.
    pub fn len(&self) -> usize {
        // TODO: решите задачу 2
        todo!()
    }

    /// `true`, если очередь пуста.
    pub fn is_empty(&self) -> bool {
        // TODO: решите задачу 2
        todo!()
    }
}

/// Задача 3. Словарь: чтение из многих потоков, запись изредка.
#[derive(Default)]
pub struct Glossary {
    #[allow(dead_code)]
    entries: RwLock<HashMap<String, String>>,
}

impl Glossary {
    /// Создаёт пустой словарь.
    pub fn new() -> Self {
        // TODO: решите задачу 3
        todo!()
    }

    /// Добавляет термин с переводом.
    #[allow(unused_variables)]
    pub fn insert(&self, term: &str, translation: &str) {
        // TODO: решите задачу 3
        todo!()
    }

    /// Возвращает копию перевода или `None`.
    #[allow(unused_variables)]
    pub fn lookup(&self, term: &str) -> Option<String> {
        // TODO: решите задачу 3
        todo!()
    }

    /// Возвращает перевод, вставляя заглушку для отсутствующего термина.
    #[allow(unused_variables)]
    pub fn define(&self, term: &str) -> String {
        // TODO: решите задачу 3
        todo!()
    }
}

/// Задача 4. `true`, пока мьютекс не отравлен.
#[allow(unused_variables)]
pub fn is_healthy<T>(mutex: &Mutex<T>) -> bool {
    // TODO: решите задачу 4
    todo!()
}

/// Задача 4. Длина списка, даже если мьютекс отравлен.
#[allow(unused_variables)]
pub fn len_after_failure<T>(items: &Mutex<Vec<T>>) -> usize {
    // TODO: решите задачу 4
    todo!()
}

/// Задача 5 со звёздочкой. Проверяет тексты в отдельных потоках,
/// складывая найденное в общий накопитель.
#[allow(unused_variables)]
pub fn parallel_filter(texts: Vec<String>, minimum: usize) -> Vec<String> {
    // TODO: решите задачу 5
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_04_tests.rs"]
mod tests;
