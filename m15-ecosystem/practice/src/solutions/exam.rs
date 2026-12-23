//! Эталонные решения практических задач экзамена Модуля 15.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.

use std::time::Duration;

use argon2::Params;
use argon2::password_hash::phc::PasswordHash;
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
        let fahrenheit = self.celsius * 1.8 + 32.0;
        let mut state = serializer.serialize_struct("Temperature", 2)?;
        state.serialize_field("celsius", &self.celsius)?;
        state.serialize_field("fahrenheit", &fahrenheit)?;
        state.end()
    }
}

/// Задача 2. Разбирает срок вида `90s`, `5m` или `2h` в `Duration`.
pub fn parse_span(text: &str) -> Result<Duration, String> {
    let Some(position) = text.find(|character: char| !character.is_ascii_digit()) else {
        return Err(format!("в «{text}» нет единицы: s, m или h"));
    };
    let (digits, unit) = text.split_at(position);
    let seconds = digits
        .parse::<u64>()
        .map_err(|_| format!("«{text}» не начинается с числа"))?;
    let multiplier = match unit {
        "s" => 1,
        "m" => 60,
        "h" => 3600,
        _ => return Err(format!("единица «{unit}» неизвестна: s, m или h")),
    };
    let total = seconds
        .checked_mul(multiplier)
        .ok_or_else(|| format!("«{text}» не помещается в Duration"))?;
    Ok(Duration::from_secs(total))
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
pub fn weak_hashes<'a>(store: &'a [Stored]) -> Vec<&'a str> {
    let mut weak = Vec::new();
    for stored in store {
        let weak_hash = match PasswordHash::new(&stored.password_hash) {
            Ok(parsed) => match Params::try_from(&parsed.params) {
                Ok(params) => {
                    params.m_cost() < REQUIRED.0
                        || params.t_cost() < REQUIRED.1
                        || params.p_cost() < REQUIRED.2
                }
                Err(_) => true,
            },
            Err(_) => true,
        };
        if weak_hash {
            weak.push(stored.login.as_str());
        }
    }
    weak
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
