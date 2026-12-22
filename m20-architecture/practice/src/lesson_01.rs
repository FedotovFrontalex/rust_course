//! Задачи урока 20.1. «Принципы без наследования».
//!
//! Проверка из папки `practice`: `cargo test lesson_01`.
//!
//! Newtype, перечисления и типажи — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Доменный тип — дан.
#[derive(Debug, PartialEq)]
pub struct UserId(pub u32);

/// Задача 1. Валидация на входе.
#[allow(unused_variables)]
pub fn user_id(id: u32) -> Result<UserId, &'static str> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Перечисление вместо иерархии — дано.
#[derive(Debug, PartialEq)]
pub enum Shape {
    Circle(f64),
    Rect(f64, f64),
}

/// Задача 2. Площадь фигуры.
#[allow(unused_variables)]
pub fn area(shape: &Shape) -> f64 {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Печать через запятую.
#[allow(unused_variables)]
pub fn joined(items: &[u32]) -> String {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Абстракция приветствия — дана.
pub trait Greeter {
    fn hello(&self) -> &'static str;
}

/// Задача 4. Реализация на русском — дана.
pub struct RusGreeter;

impl Greeter for RusGreeter {
    fn hello(&self) -> &'static str {
        "привет"
    }
}

/// Задача 4. Реализация на английском — дана.
pub struct EnGreeter;

impl Greeter for EnGreeter {
    fn hello(&self) -> &'static str {
        "hello"
    }
}

/// Задача 4. Одна функция для любых реализаций.
#[allow(unused_variables)]
pub fn message(greeter: &impl Greeter) -> String {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Уведомители — даны.
pub trait Notifier {
    fn notify(&self, text: &str) -> String;
}

/// Задача 5 со звёздочкой. Громкий уведомитель — дан.
pub struct LoudNotifier;

impl Notifier for LoudNotifier {
    fn notify(&self, text: &str) -> String {
        String::from(text)
    }
}

/// Задача 5 со звёздочкой. Тихий уведомитель — дан.
pub struct QuietNotifier;

impl Notifier for QuietNotifier {
    fn notify(&self, _text: &str) -> String {
        String::new()
    }
}

/// Задача 5 со звёздочкой. Сколько ответили непусто.
#[allow(unused_variables)]
pub fn notify_all(notifiers: &[Box<dyn Notifier>], text: &str) -> usize {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_01_tests.rs"]
mod tests;
