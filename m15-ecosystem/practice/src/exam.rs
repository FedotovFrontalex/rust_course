//! Практические задачи экзамена Модуля 15.
//!
//! Проверка из папки `practice`: `cargo test exam`.
//!
//! Задача 1 — сериализация без `derive`, задача 2 — собственный разбор значения
//! для `clap`, задача 3 — аудит отпечатков паролей. Эталонные решения:
//! `cargo test --features solutions exam`.

use std::time::Duration;

use clap::Parser;
use serde::ser::SerializeStruct;

/// Задача 1. Температура: в JSON попадают и градусы Цельсия, и Фаренгейта.
#[derive(Debug)]
pub struct Temperature {
    /// Значение в градусах Цельсия.
    pub celsius: f64,
}

impl serde::Serialize for Temperature {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        // TODO: решите задачу 1
        // Заготовка пишет только Цельсий: поля `fahrenheit` в JSON нет.
        let mut state = serializer.serialize_struct("Temperature", 1)?;
        state.serialize_field("celsius", &self.celsius)?;
        state.end()
    }
}

/// Задача 2. Разбирает срок вида `90s`, `5m` или `2h` в `Duration`.
#[allow(unused_variables)]
pub fn parse_span(text: &str) -> Result<Duration, String> {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Аргументы программы с параметром `--timeout СРОК` (задача 2).
#[derive(Debug, Parser)]
#[command(name = "timer")]
pub struct Cli {
    /// Сколько ждать: число и единица `s`, `m` или `h`.
    #[arg(long, value_name = "СРОК", value_parser = parse_span)]
    pub timeout: Duration,
}

/// Требования политики паролей: `(память, проходы, ветки)` (задача 3).
pub const REQUIRED: (u32, u32, u32) = (19_456, 2, 1);

/// Запись хранилища с отпечатком пароля (задача 3).
#[derive(Debug, Clone)]
pub struct Stored {
    /// Имя для входа.
    pub login: String,
    /// Отпечаток пароля — строка формата PHC.
    pub password_hash: String,
}

/// Задача 3. Возвращает логины, чей отпечаток слабее политики.
///
/// Запись считается слабой, если строка не разбирается, параметры не читаются
/// или хоть один из них меньше требуемого.
#[allow(unused_variables)]
pub fn weak_hashes<'a>(store: &'a [Stored]) -> Vec<&'a str> {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
