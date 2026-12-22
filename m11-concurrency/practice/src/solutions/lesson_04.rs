//! Эталонные решения задач урока 11.4.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_04`.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::time::Duration;

/// Задача 1. Каждый метод захватывает блокировку на одну операцию.
#[derive(Default)]
pub struct Counter {
    count: Mutex<u64>,
}

impl Counter {
    /// Создаёт счётчик с нулём.
    pub fn new() -> Self {
        Counter::default()
    }

    /// Увеличивает счётчик на единицу.
    pub fn click(&self) {
        let mut count = self.count.lock().unwrap();
        *count += 1;
    }

    /// Возвращает текущее значение.
    pub fn get(&self) -> u64 {
        *self.count.lock().unwrap()
    }
}

/// Задача 2. Очередь под мьютексом: первым пришёл — первым ушёл.
#[derive(Default)]
pub struct Queue {
    items: Mutex<VecDeque<String>>,
}

impl Queue {
    /// Создаёт пустую очередь.
    pub fn new() -> Self {
        Queue::default()
    }

    /// Добавляет элемент в конец.
    pub fn push(&self, item: String) {
        self.items.lock().unwrap().push_back(item);
    }

    /// Убирает элемент из начала; `None`, если очередь пуста.
    pub fn pop(&self) -> Option<String> {
        self.items.lock().unwrap().pop_front()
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

/// Задача 3. Чтение — под общей блокировкой, проверка с вставкой — под исключительной.
#[derive(Default)]
pub struct Glossary {
    entries: RwLock<HashMap<String, String>>,
}

impl Glossary {
    /// Создаёт пустой словарь.
    pub fn new() -> Self {
        Glossary::default()
    }

    /// Добавляет термин с переводом.
    pub fn insert(&self, term: &str, translation: &str) {
        self.entries
            .write()
            .unwrap()
            .insert(term.to_string(), translation.to_string());
    }

    /// Возвращает копию перевода или `None`.
    pub fn lookup(&self, term: &str) -> Option<String> {
        self.entries.read().unwrap().get(term).cloned()
    }

    /// Возвращает перевод, вставляя заглушку для отсутствующего термина.
    pub fn define(&self, term: &str) -> String {
        self.entries
            .write()
            .unwrap()
            .entry(term.to_string())
            .or_insert_with(|| String::from("(нет перевода)"))
            .clone()
    }
}

/// Задача 4. Отравление видно без захвата блокировки.
pub fn is_healthy<T>(mutex: &Mutex<T>) -> bool {
    !mutex.is_poisoned()
}

/// Задача 4. Охрана достаётся из ошибки: данные доступны и после сбоя.
pub fn len_after_failure<T>(items: &Mutex<Vec<T>>) -> usize {
    items.lock().unwrap_or_else(|error| error.into_inner()).len()
}

/// Задача 5 со звёздочкой. Общий накопитель: под блокировкой только `push`.
pub fn parallel_filter(texts: Vec<String>, minimum: usize) -> Vec<String> {
    let found: Arc<Mutex<Vec<(usize, String)>>> = Arc::new(Mutex::new(Vec::new()));

    let handles: Vec<_> = texts
        .into_iter()
        .enumerate()
        .map(|(index, text)| {
            let found = Arc::clone(&found);
            thread::spawn(move || {
                // Медленная проверка — вне блокировки.
                thread::sleep(Duration::from_millis(40));
                if text.chars().count() >= minimum {
                    found.lock().unwrap().push((index, text));
                }
            })
        })
        .collect();

    for handle in handles {
        handle.join().unwrap();
    }

    let mut found = found.lock().unwrap().clone();
    found.sort();
    found.into_iter().map(|(_, text)| text).collect()
}

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;
