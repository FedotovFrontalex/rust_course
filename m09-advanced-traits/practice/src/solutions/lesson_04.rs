//! Эталонные решения задач урока 9.4.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_04`.

use std::any::Any;
use std::fmt;
use std::marker::PhantomData;

/// Задача 1. `?Sized` пропускает `str`, `[T]` и `dyn Trait`.
pub fn describe<T: fmt::Debug + ?Sized>(value: &T) -> String {
    format!("{value:?}")
}

/// Пользователь.
pub struct User;

/// Заказ.
pub struct Order;

/// Идентификатор, вид которого задан параметром типа.
pub struct Id<T> {
    /// Числовая часть.
    value: u64,
    /// Маркер: значения типа `T` нет, но тип «как будто» хранится.
    marker: PhantomData<T>,
}

impl<T> Id<T> {
    /// Задача 2.
    pub fn new(value: u64) -> Self {
        Id {
            value,
            marker: PhantomData,
        }
    }

    /// Задача 2.
    pub fn value(&self) -> u64 {
        self.value
    }
}

/// Задача 3.
pub fn kind_of(value: &dyn Any) -> &'static str {
    if value.downcast_ref::<i32>().is_some() {
        "число"
    } else if value.downcast_ref::<String>().is_some() {
        "строка"
    } else {
        "другое"
    }
}

/// Код детали: сравнивается без учёта регистра.
#[derive(Debug)]
pub struct Code(String);

impl Code {
    /// Создаёт код.
    pub fn new(text: &str) -> Self {
        Code(String::from(text))
    }
}

/// Задача 4. Регистр при сравнении не учитывается.
impl PartialEq for Code {
    fn eq(&self, other: &Self) -> bool {
        self.0.to_lowercase() == other.0.to_lowercase()
    }
}

/// Задача 4.
impl Eq for Code {}

/// Задача 4. Печать — заглавными буквами.
impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.to_uppercase())
    }
}

/// Задача 5 со звёздочкой.
pub fn as_number(value: Box<dyn Any>) -> Result<i32, Box<dyn Any>> {
    value.downcast::<i32>().map(|number| *number)
}

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;
