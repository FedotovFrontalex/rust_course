//! Эталонные решения задач урока 9.3.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_03`.

use std::fmt::Display;

/// Источник показаний.
pub trait Device {
    /// Что отдаёт датчик.
    type Reading;

    /// Текущее показание.
    fn read(&self) -> Self::Reading;
}

/// Комнатный термометр.
pub struct Thermometer;

impl Device for Thermometer {
    type Reading = f64;

    fn read(&self) -> Self::Reading {
        21.5
    }
}

/// Счётчик посетителей.
pub struct Counter;

/// Задача 1.
impl Device for Counter {
    type Reading = u32;

    fn read(&self) -> Self::Reading {
        42
    }
}

/// Груз.
pub struct Cargo {
    /// Масса в граммах.
    pub weight: u32,
}

impl Cargo {
    /// Задача 2. Предельная масса в граммах.
    pub const MAX_WEIGHT: u32 = 20_000;
}

/// Ограничение по массе.
pub trait Limit {
    /// Предельная масса в граммах.
    const MAX_WEIGHT: u32;

    /// Проходит ли объект по массе.
    fn is_allowed(&self) -> bool;
}

/// Задача 2.
impl Limit for Cargo {
    const MAX_WEIGHT: u32 = Cargo::MAX_WEIGHT;

    fn is_allowed(&self) -> bool {
        self.weight <= Self::MAX_WEIGHT
    }
}

/// Запись в журнале аудита. Требует `Display`.
pub trait Audited: Display {
    /// Строка для журнала аудита.
    fn audit_line(&self) -> String {
        format!("[аудит] {self}")
    }
}

/// Платёж.
pub struct Payment {
    /// Сумма.
    pub amount: u32,
}

/// Задача 3. Супертрейт реализуют первым.
impl Display for Payment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "платёж: {}", self.amount)
    }
}

/// Задача 3. Метод достался по умолчанию.
impl Audited for Payment {}

/// Отчёт.
pub struct Report;

/// Заголовок для читателей.
pub trait Titled {
    /// Заголовок.
    fn title(&self) -> String;
}

/// Заголовок для журнала.
pub trait Logged {
    /// Заголовок.
    fn title(&self) -> String;
}

impl Titled for Report {
    fn title(&self) -> String {
        String::from("Отчёт за квартал")
    }
}

impl Logged for Report {
    fn title(&self) -> String {
        String::from("[журнал] отчёт за квартал")
    }
}

/// Задача 4. Полный синтаксис снимает неоднозначность.
pub fn both_titles(report: &Report) -> (String, String) {
    (
        <Report as Titled>::title(report),
        <Report as Logged>::title(report),
    )
}

/// Текст в фигурных скобках.
pub trait Braced {
    /// Значение, заключённое в фигурные скобки.
    fn braced(&self) -> String;
}

/// Задача 5 со звёздочкой. Blanket-реализация для всех типов с `Display`.
impl<T: Display> Braced for T {
    fn braced(&self) -> String {
        format!("{{{self}}}")
    }
}

#[cfg(test)]
#[path = "../lesson_03_tests.rs"]
mod tests;
