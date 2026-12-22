//! Эталонные решения задач урока 20.1. «Принципы без наследования».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_01`.

/// Задача 1. Доменный тип — дан.
#[derive(Debug, PartialEq)]
pub struct UserId(pub u32);

/// Задача 1. Валидация на входе.
pub fn user_id(id: u32) -> Result<UserId, &'static str> {
    if id == 0 {
        Err("идентификатор не может быть нулём")
    } else {
        Ok(UserId(id))
    }
}

/// Задача 2. Перечисление вместо иерархии — дано.
#[derive(Debug, PartialEq)]
pub enum Shape {
    Circle(f64),
    Rect(f64, f64),
}

/// Задача 2. Площадь фигуры.
pub fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(radius) => std::f64::consts::PI * radius * radius,
        Shape::Rect(a, b) => a * b,
    }
}

/// Задача 3. Печать через запятую.
pub fn joined(items: &[u32]) -> String {
    items
        .iter()
        .map(|item| item.to_string())
        .collect::<Vec<String>>()
        .join(", ")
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
pub fn message(greeter: &impl Greeter) -> String {
    format!("say: {}", greeter.hello())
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
pub fn notify_all(notifiers: &[Box<dyn Notifier>], text: &str) -> usize {
    notifiers
        .iter()
        .filter(|notifier| !notifier.notify(text).is_empty())
        .count()
}

#[cfg(test)]
#[path = "../lesson_01_tests.rs"]
mod tests;
