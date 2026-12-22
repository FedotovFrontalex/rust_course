//! Эталонные решения задач урока 5.6.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_06`.

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
pub enum MathError {
    DivisionByZero,
    NegativeRoot(f64),
}

/// Задача 1.
impl fmt::Display for MathError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            MathError::DivisionByZero => write!(f, "деление на ноль"),
            MathError::NegativeRoot(value) => {
                write!(f, "корень из отрицательного числа: {}", value)
            }
        }
    }
}

/// Метка «это ошибка».
impl std::error::Error for MathError {}

/// Задача 2.
pub fn divide(dividend: i64, divisor: i64) -> Result<i64, MathError> {
    if divisor == 0 {
        return Err(MathError::DivisionByZero);
    }
    Ok(dividend / divisor)
}

/// Задача 2.
pub fn sqrt(value: f64) -> Result<f64, MathError> {
    if value < 0.0 {
        return Err(MathError::NegativeRoot(value));
    }
    Ok(value.sqrt())
}

#[derive(Debug)]
pub enum SettingsError {
    NotANumber(ParseIntError),
    OutOfRange(i32),
}

/// Задача 3.
impl From<ParseIntError> for SettingsError {
    fn from(cause: ParseIntError) -> Self {
        SettingsError::NotANumber(cause)
    }
}

/// Задача 3.
pub fn parse_age(text: &str) -> Result<u8, SettingsError> {
    let value: i32 = text.trim().parse()?;
    if value < 0 || value > 150 {
        return Err(SettingsError::OutOfRange(value));
    }
    Ok(value as u8)
}

/// Задача 4.
impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SettingsError::NotANumber(cause) => {
                write!(f, "возраст должен быть числом: {}", cause)
            }
            SettingsError::OutOfRange(value) => {
                write!(f, "возраст вне диапазона: {}", value)
            }
        }
    }
}

impl Error for SettingsError {
    /// Задача 4.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            SettingsError::NotANumber(cause) => Some(cause),
            SettingsError::OutOfRange(_) => None,
        }
    }
}

/// Задача 5.
pub fn load_number(path: &str) -> Result<i32, Box<dyn Error>> {
    let text = std::fs::read_to_string(path)?;
    let number = text.trim().parse::<i32>()?;
    Ok(number)
}

#[cfg(test)]
#[path = "../lesson_06_tests.rs"]
mod tests;
