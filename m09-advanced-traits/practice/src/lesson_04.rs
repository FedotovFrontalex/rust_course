//! Задачи урока 9.4. Ограничения и маркеры.
//!
//! Проверка из папки `practice`: `cargo test lesson_04`.

use std::any::Any;
use std::fmt;
use std::marker::PhantomData;

/// Задача 1. Отладочная печать значения.
///
/// Пример: «кот» даёт `"кот"` в кавычках, срез `[1, 2]` — `[1, 2]`.
#[allow(unused_variables)]
pub fn describe<T: fmt::Debug>(value: &T) -> String {
    // TODO: решите задачу 1
    todo!()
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
    /// Задача 2. Создаёт идентификатор.
    #[allow(unused_variables)]
    pub fn new(value: u64) -> Self {
        // TODO: решите задачу 2
        todo!()
    }

    /// Задача 2. Числовая часть.
    pub fn value(&self) -> u64 {
        // TODO: решите задачу 2
        todo!()
    }
}

/// Задача 3. Называет вид значения.
///
/// Примеры: `7` типа `i32` — «число», строка «кот» — «строка».
#[allow(unused_variables)]
pub fn kind_of(value: &dyn Any) -> &'static str {
    // TODO: решите задачу 3
    todo!()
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

// Задача 4. Реализуйте для `Code` типажи `PartialEq` и `Display`:
// коды равны при совпадении без учёта регистра, печать — заглавными буквами.

/// Задача 5 со звёздочкой. Достаёт `i32` из `Box` с произвольным значением.
#[allow(unused_variables)]
pub fn as_number(value: Box<dyn Any>) -> Result<i32, Box<dyn Any>> {
    // TODO: решите задачу 5
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_04_tests.rs"]
mod tests;
