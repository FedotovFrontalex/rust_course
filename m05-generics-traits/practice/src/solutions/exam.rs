//! Эталонные решения практических задач экзамена по модулю 5.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.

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

/// Задача 1.
impl Priced for Book {
    fn price(&self) -> u32 {
        100 + 2 * self.pages
    }
}

/// Задача 1.
impl Priced for Toy {
    fn price(&self) -> u32 {
        300 * self.size
    }
}

/// Задача 1.
pub fn total_price<T: Priced>(items: &[T]) -> u32 {
    let mut total = 0;
    for item in items {
        total += item.price();
    }
    total
}

#[derive(Debug)]
pub enum ParseError {
    Empty,
    NotANumber(ParseIntError),
}

/// Задача 2.
impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "пустой ввод"),
            ParseError::NotANumber(cause) => write!(f, "не число: {}", cause),
        }
    }
}

impl Error for ParseError {
    /// Задача 2.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ParseError::NotANumber(cause) => Some(cause),
            ParseError::Empty => None,
        }
    }
}

/// Задача 2.
impl From<ParseIntError> for ParseError {
    fn from(cause: ParseIntError) -> Self {
        ParseError::NotANumber(cause)
    }
}

/// Задача 2.
pub fn parse_number(text: &str) -> Result<i32, ParseError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(ParseError::Empty);
    }
    let number = text.parse::<i32>()?;
    Ok(number)
}

/// Оценка от 2 до 5.
#[derive(Debug)]
pub struct Mark {
    pub value: u8,
}

/// Задача 3.
impl TryFrom<i32> for Mark {
    type Error = String;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        if value >= 2 && value <= 5 {
            Ok(Mark {
                value: value as u8,
            })
        } else {
            Err(String::from("оценка вне диапазона от 2 до 5"))
        }
    }
}

/// Задача 3.
impl fmt::Display for Mark {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "оценка {}", self.value)
    }
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
