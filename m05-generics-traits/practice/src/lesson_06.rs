//! Задачи урока 5.6. Собственные ошибки.
//!
//! Проверка из папки `practice`: `cargo test lesson_06`.

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
pub enum MathError {
    DivisionByZero,
    NegativeRoot(f64),
}

/// Задача 1. Сообщения: «деление на ноль» и «корень из отрицательного числа: -4».
impl fmt::Display for MathError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // TODO: match self { MathError::DivisionByZero => write!(f, "деление на ноль"), … }
        todo!()
    }
}

/// Метка «это ошибка»: `Debug` и `Display` уже есть.
impl std::error::Error for MathError {}

/// Задача 2. Деление целых чисел; на ноль — `DivisionByZero`.
///
/// Пример: `divide(10, 2)` даёт `Ok(5)`.
#[allow(unused_variables)]
pub fn divide(dividend: i64, divisor: i64) -> Result<i64, MathError> {
    // TODO: if divisor == 0 { return Err(MathError::DivisionByZero); }
    todo!()
}

/// Задача 2. Квадратный корень; из отрицательного — `NegativeRoot(число)`.
///
/// Пример: `sqrt(9.0)` даёт `Ok(3.0)`.
#[allow(unused_variables)]
pub fn sqrt(value: f64) -> Result<f64, MathError> {
    // TODO: if value < 0.0 { return Err(MathError::NegativeRoot(value)); }
    todo!()
}

#[derive(Debug)]
pub enum SettingsError {
    NotANumber(ParseIntError),
    OutOfRange(i32),
}

/// Задача 3. Ошибка разбора превращается в `NotANumber`.
impl From<ParseIntError> for SettingsError {
    fn from(cause: ParseIntError) -> Self {
        // TODO: SettingsError::NotANumber(cause)
        todo!()
    }
}

/// Задача 3. Возраст от 0 до 150; вне диапазона — `OutOfRange(число)`.
///
/// Пример: «30» даёт `Ok(30)`, «300» — `OutOfRange(300)`.
#[allow(unused_variables)]
pub fn parse_age(text: &str) -> Result<u8, SettingsError> {
    // TODO: let value: i32 = text.trim().parse()?; затем проверьте диапазон
    todo!()
}

/// Задача 4. Сообщения: «возраст должен быть числом: …» и «возраст вне диапазона: …».
impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // TODO: match self { SettingsError::NotANumber(cause) => …, OutOfRange(value) => … }
        todo!()
    }
}

impl Error for SettingsError {
    /// Задача 4. У `NotANumber` причина есть, у `OutOfRange` — нет.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        // TODO: match self { SettingsError::NotANumber(cause) => Some(cause), _ => None }
        todo!()
    }
}

/// Задача 5 со звёздочкой. Число из файла; подходит любая ошибка.
#[allow(unused_variables)]
pub fn load_number(path: &str) -> Result<i32, Box<dyn Error>> {
    // TODO: прочитайте файл и разберите текст через два знака ?
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_06_tests.rs"]
mod tests;
