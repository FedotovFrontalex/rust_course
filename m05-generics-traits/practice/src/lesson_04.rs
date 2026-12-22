//! Задачи урока 5.4. Преобразования типов.
//!
//! Проверка из папки `practice`: `cargo test lesson_04`.

use std::num::ParseIntError;

pub struct Celsius {
    pub degrees: f64,
}

pub struct Fahrenheit {
    pub degrees: f64,
}

/// Задача 1. Градусы Фаренгейта: умножить на 9, разделить на 5, прибавить 32.
impl From<Celsius> for Fahrenheit {
    fn from(value: Celsius) -> Self {
        // TODO: Fahrenheit { degrees: value.degrees * 9.0 / 5.0 + 32.0 }
        todo!()
    }
}

#[derive(Debug, PartialEq)]
pub struct Email {
    pub address: String,
}

/// Задача 2. Адрес обязателен со знаком @; иначе отказ со строкой «нет знака @».
impl TryFrom<String> for Email {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        // TODO: if value.contains('@') { Ok(Email { address: value }) } else { Err(…) }
        todo!()
    }
}

#[derive(Debug, PartialEq)]
pub struct Percent {
    pub value: u8,
}

/// Задача 3. Проценты от 0 до 100; иначе отказ со строкой
/// «проценты вне диапазона от 0 до 100».
impl TryFrom<i32> for Percent {
    type Error = String;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        // TODO: проверьте диапазон, затем Ok(Percent { value: value as u8 })
        todo!()
    }
}

/// Задача 4. Крик: текст заглавными буквами и знак !.
///
/// Пример: «кот» даёт «КОТ!».
#[allow(unused_variables)]
pub fn shout(text: impl AsRef<str>) -> String {
    // TODO: let text = text.as_ref(); format!("{}!", text.to_uppercase())
    todo!()
}

#[derive(Debug, PartialEq)]
pub enum SettingsError {
    NotANumber,
    PortOutOfRange,
}

/// Задача 5 со звёздочкой. Ошибка разбора превращается в свою ошибку.
impl From<ParseIntError> for SettingsError {
    fn from(_: ParseIntError) -> Self {
        // TODO: SettingsError::NotANumber
        todo!()
    }
}

/// Задача 5 со звёздочкой. Порт: целое число от 0 до 65535.
///
/// Пример: «8080» даёт `Ok(8080)`, «70000» — `PortOutOfRange`.
#[allow(unused_variables)]
pub fn parse_port(text: &str) -> Result<u16, SettingsError> {
    // TODO: let value: i32 = text.trim().parse()?;
    // TODO: u16::try_from(value).map_err(|_| SettingsError::PortOutOfRange)
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_04_tests.rs"]
mod tests;
