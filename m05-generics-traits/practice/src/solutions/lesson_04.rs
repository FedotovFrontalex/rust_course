//! Эталонные решения задач урока 5.4.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_04`.

use std::num::ParseIntError;

pub struct Celsius {
    pub degrees: f64,
}

pub struct Fahrenheit {
    pub degrees: f64,
}

/// Задача 1.
impl From<Celsius> for Fahrenheit {
    fn from(value: Celsius) -> Self {
        Fahrenheit {
            degrees: value.degrees * 9.0 / 5.0 + 32.0,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Email {
    pub address: String,
}

/// Задача 2.
impl TryFrom<String> for Email {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.contains('@') {
            Ok(Email { address: value })
        } else {
            Err(String::from("нет знака @"))
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Percent {
    pub value: u8,
}

/// Задача 3.
impl TryFrom<i32> for Percent {
    type Error = String;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        if value >= 0 && value <= 100 {
            Ok(Percent {
                value: value as u8,
            })
        } else {
            Err(String::from("проценты вне диапазона от 0 до 100"))
        }
    }
}

/// Задача 4.
pub fn shout(text: impl AsRef<str>) -> String {
    let text = text.as_ref();
    format!("{}!", text.to_uppercase())
}

#[derive(Debug, PartialEq)]
pub enum SettingsError {
    NotANumber,
    PortOutOfRange,
}

/// Задача 5.
impl From<ParseIntError> for SettingsError {
    fn from(_: ParseIntError) -> Self {
        SettingsError::NotANumber
    }
}

/// Задача 5.
pub fn parse_port(text: &str) -> Result<u16, SettingsError> {
    let value: i32 = text.trim().parse()?;
    u16::try_from(value).map_err(|_| SettingsError::PortOutOfRange)
}

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;
