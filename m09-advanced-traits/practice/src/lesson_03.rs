//! Задачи урока 9.3. Ассоциированные типы.
//!
//! Проверка из папки `practice`: `cargo test lesson_03`.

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
        // TODO: решите задачу 1
        todo!()
    }
}

/// Счётчик посетителей.
pub struct Counter;

// Задача 1. Реализуйте `Device` для `Counter`: показание — число 42 типа `u32`.

/// Груз.
pub struct Cargo {
    /// Масса в граммах.
    pub weight: u32,
}

impl Cargo {
    // Задача 2. Объявите здесь константу `MAX_WEIGHT` типа `u32`, равную 20 000.
}

/// Ограничение по массе.
pub trait Limit {
    /// Предельная масса в граммах.
    const MAX_WEIGHT: u32;

    /// Проходит ли объект по массе.
    fn is_allowed(&self) -> bool;
}

// Задача 2. Реализуйте `Limit` для `Cargo`.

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

// Задача 3. Реализуйте `Display` и `Audited` для `Payment`.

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

/// Задача 4. Оба заголовка: для читателей и для журнала.
#[allow(unused_variables)]
pub fn both_titles(report: &Report) -> (String, String) {
    // TODO: решите задачу 4
    todo!()
}

/// Текст в фигурных скобках.
pub trait Braced {
    /// Значение, заключённое в фигурные скобки.
    fn braced(&self) -> String;
}

// Задача 5 со звёздочкой. Напишите blanket-реализацию `Braced`
// для всех типов с `Display`.

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_03_tests.rs"]
mod tests;
