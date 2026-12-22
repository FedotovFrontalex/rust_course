//! Практические задачи экзамена по модулю 5.
//!
//! Проверка из папки `practice`: `cargo test exam`.

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

/// Умение называть свою цену.
pub trait Priced {
    fn price(&self) -> u32;
}

pub struct Book {
    pub pages: u32,
}

pub struct Toy {
    pub size: u32,
}

/// Задача 1. Книга: 100 плюс 2 за каждую страницу.
impl Priced for Book {
    fn price(&self) -> u32 {
        // TODO: решите задачу
        todo!()
    }
}

/// Задача 1. Игрушка: 300 за каждую единицу размера.
impl Priced for Toy {
    fn price(&self) -> u32 {
        // TODO: решите задачу
        todo!()
    }
}

/// Задача 1. Общая стоимость значений любого типа с умением `Priced`.
///
/// Пример: книги на 100 и на 50 страниц вместе стоят 500.
#[allow(unused_variables)]
pub fn total_price<T: Priced>(items: &[T]) -> u32 {
    // TODO: решите задачу
    todo!()
}

#[derive(Debug)]
pub enum ParseError {
    Empty,
    NotANumber(ParseIntError),
}

/// Задача 2. Сообщения: «пустой ввод» и «не число: …».
impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // TODO: решите задачу
        todo!()
    }
}

impl Error for ParseError {
    /// Задача 2. Причина есть только у `NotANumber`.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        // TODO: решите задачу
        todo!()
    }
}

/// Задача 2. Ошибка разбора превращается в `NotANumber`.
impl From<ParseIntError> for ParseError {
    fn from(cause: ParseIntError) -> Self {
        // TODO: решите задачу
        todo!()
    }
}

/// Задача 2. Число из текста; пустой ввод — `Empty`.
///
/// Пример: « 42 » даёт `Ok(42)`, «кот» — `NotANumber` с причиной.
#[allow(unused_variables)]
pub fn parse_number(text: &str) -> Result<i32, ParseError> {
    // TODO: решите задачу
    todo!()
}

/// Оценка от 2 до 5.
#[derive(Debug)]
pub struct Mark {
    pub value: u8,
}

/// Задача 3. Только оценки от 2 до 5; иначе отказ
/// со строкой «оценка вне диапазона от 2 до 5».
impl TryFrom<i32> for Mark {
    type Error = String;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        // TODO: решите задачу
        todo!()
    }
}

/// Задача 3. Печать: «оценка 5».
impl fmt::Display for Mark {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // TODO: решите задачу
        todo!()
    }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
