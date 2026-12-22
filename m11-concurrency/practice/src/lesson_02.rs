//! Задачи урока 11.2. `Send` и `Sync`.
//!
//! Проверка из папки `practice`: `cargo test lesson_02`.
//! Тесты не компилируются, пока типы не станут потокобезопасными, — это и есть задание.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

/// Задача 1. Сообщение, которое нужно передать в другой поток.
pub struct Message {
    pub title: Rc<str>,
    pub body: Rc<String>,
}

impl Message {
    pub fn new(title: &str, body: &str) -> Self {
        Message {
            title: Rc::from(title),
            body: Rc::new(String::from(body)),
        }
    }

    /// Суммарное число символов в названии и тексте.
    pub fn length(&self) -> usize {
        self.title.chars().count() + self.body.chars().count()
    }
}

/// Задача 2. Задача с замыканием: должна уходить в другой поток.
pub struct Task {
    pub name: String,
    pub action: Box<dyn Fn() -> String>,
}

impl Task {
    pub fn new(name: &str, action: impl Fn() -> String + 'static) -> Self {
        Task {
            name: String::from(name),
            action: Box::new(action),
        }
    }
}

/// Задача 3. Отчёт, который делят между потоками через `Arc`.
pub struct Report {
    pub title: String,
    pub rows: Vec<u32>,
    pub summary: RefCell<String>,
}

impl Report {
    pub fn new(title: &str, rows: Vec<u32>, author: &str) -> Self {
        Report {
            title: String::from(title),
            summary: RefCell::new(format!("{} строк, автор {author}", rows.len())),
            rows,
        }
    }

    pub fn summary(&self) -> String {
        self.summary.borrow().clone()
    }
}

/// Задача 4. Передаёт `value` в новый поток, применяет там `work`
/// и возвращает результат.
#[allow(unused_variables)]
pub fn compute_elsewhere<T, U, F>(value: T, work: F) -> U
where
    T: Send + 'static,
    U: Send + 'static,
    F: FnOnce(T) -> U + Send + 'static,
{
    // TODO: решите задачу 4
    todo!()
}

/// Задача 5 со звёздочкой. Обрабатывает каждый элемент в своём потоке,
/// а `shared` все потоки делят только для чтения.
#[allow(unused_variables)]
pub fn map_with_shared<T, U, R, F>(items: Vec<T>, shared: Arc<U>, work: F) -> Vec<R>
where
    T: Send + 'static,
    U: Send + Sync + 'static,
    R: Send + 'static,
    F: Fn(&U, T) -> R + Send + Sync + 'static,
{
    // TODO: решите задачу 5
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_02_tests.rs"]
mod tests;
