//! Эталонные решения задач урока 11.2.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_02`.

use std::sync::Arc;
use std::thread;

/// Задача 1. `Arc` вместо `Rc`: счётчик владельцев потокобезопасен.
pub struct Message {
    pub title: Arc<str>,
    pub body: Arc<String>,
}

impl Message {
    pub fn new(title: &str, body: &str) -> Self {
        Message {
            title: Arc::from(title),
            body: Arc::new(String::from(body)),
        }
    }

    /// Суммарное число символов в названии и тексте.
    pub fn length(&self) -> usize {
        self.title.chars().count() + self.body.chars().count()
    }
}

/// Задача 2. В тип поля и в параметр конструктора добавлено `+ Send`.
pub struct Task {
    pub name: String,
    pub action: Box<dyn Fn() -> String + Send>,
}

impl Task {
    pub fn new(name: &str, action: impl Fn() -> String + Send + 'static) -> Self {
        Task {
            name: String::from(name),
            action: Box::new(action),
        }
    }
}

/// Задача 3. Сводка после создания не меняется — обычная `String`.
pub struct Report {
    pub title: String,
    pub rows: Vec<u32>,
    pub summary: String,
}

impl Report {
    pub fn new(title: &str, rows: Vec<u32>, author: &str) -> Self {
        Report {
            title: String::from(title),
            summary: format!("{} строк, автор {author}", rows.len()),
            rows,
        }
    }

    pub fn summary(&self) -> String {
        self.summary.clone()
    }
}

/// Задача 4. Значение и функция переезжают в поток, результат возвращается.
pub fn compute_elsewhere<T, U, F>(value: T, work: F) -> U
where
    T: Send + 'static,
    U: Send + 'static,
    F: FnOnce(T) -> U + Send + 'static,
{
    thread::spawn(move || work(value)).join().expect("поток паниковал")
}

/// Задача 5 со звёздочкой. Общие данные и функция живут в `Arc`.
pub fn map_with_shared<T, U, R, F>(items: Vec<T>, shared: Arc<U>, work: F) -> Vec<R>
where
    T: Send + 'static,
    U: Send + Sync + 'static,
    R: Send + 'static,
    F: Fn(&U, T) -> R + Send + Sync + 'static,
{
    let work = Arc::new(work);

    let handles: Vec<_> = items
        .into_iter()
        .map(|item| {
            let shared = Arc::clone(&shared);
            let work = Arc::clone(&work);
            thread::spawn(move || (*work)(&shared, item))
        })
        .collect();

    handles
        .into_iter()
        .map(|handle| handle.join().expect("поток паниковал"))
        .collect()
}

#[cfg(test)]
#[path = "../lesson_02_tests.rs"]
mod tests;
