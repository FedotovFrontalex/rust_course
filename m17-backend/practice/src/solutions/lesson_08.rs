//! Эталонные решения задач урока 17.8. «Тестирование сервиса».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_08`.

use std::sync::Mutex;

/// Граница хранилища задач (урок 17.2).
pub trait TaskStore: Send + Sync {
    /// Сохраняет задачу и возвращает номер.
    fn add(&self, title: String) -> Result<i64, String>;
    /// Читает задачу по номеру.
    fn get(&self, id: i64) -> Result<Option<String>, String>;
}

/// Задача 1. Мок-хранилище: журнал вызовов и сценарий отказа.
#[derive(Debug)]
pub struct MockTasks {
    /// Вызовы в порядке поступления: «add <текст>» и «get <номер>».
    pub calls: Mutex<Vec<String>>,
    /// Если включено — методы отказывают.
    pub fail: bool,
}

impl MockTasks {
    /// Мок, который всё принимает.
    pub fn accepting() -> Self {
        MockTasks {
            calls: Mutex::new(Vec::new()),
            fail: false,
        }
    }

    /// Мок, который всё отказывает.
    pub fn failing() -> Self {
        MockTasks {
            calls: Mutex::new(Vec::new()),
            fail: true,
        }
    }

    /// Копия журнала вызовов.
    pub fn calls(&self) -> Vec<String> {
        self.calls.lock().expect("мьютекс свободен").clone()
    }
}

impl TaskStore for MockTasks {
    fn add(&self, title: String) -> Result<i64, String> {
        let mut calls = self.calls.lock().expect("мьютекс свободен");
        calls.push(format!("add {title}"));
        drop(calls);
        if self.fail {
            return Err(String::from("хранилище отказало"));
        }
        let count = self.calls.lock().expect("мьютекс свободен").len() as i64;
        Ok(count)
    }

    fn get(&self, id: i64) -> Result<Option<String>, String> {
        let mut calls = self.calls.lock().expect("мьютекс свободен");
        calls.push(format!("get {id}"));
        drop(calls);
        if self.fail {
            return Err(String::from("хранилище отказало"));
        }
        Ok(Some(String::from("мок")))
    }
}

/// Задача 5 со звёздочкой. Граница уведомлений: типаж без HTTP.
pub trait Mailer: Send + Sync {
    /// Отправляет уведомление.
    fn send(&self, to: &str, text: &str);
}

/// Задача 5 со звёздочкой. Мок-почтальон с журналом отправок.
#[derive(Debug, Default)]
pub struct MockMailer {
    /// Пары «адрес, текст» в порядке отправки.
    pub sent: Mutex<Vec<(String, String)>>,
}

impl Mailer for MockMailer {
    fn send(&self, to: &str, text: &str) {
        let mut sent = self.sent.lock().expect("мьютекс свободен");
        sent.push((String::from(to), String::from(text)));
    }
}

/// Сервис уведомлений над любым почтальоном.
pub struct Notifier<M: Mailer> {
    mailer: M,
}

impl<M: Mailer> Notifier<M> {
    /// Сервис над почтальоном.
    pub fn new(mailer: M) -> Self {
        Notifier { mailer }
    }

    /// Уведомляет пользователя.
    pub fn notify(&self, to: &str, text: &str) {
        self.mailer.send(to, text);
    }
}

#[cfg(test)]
#[path = "../lesson_08_tests.rs"]
mod tests;
