//! Эталонные решения задач урока 10.3.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_03`.

#[cfg(test)]
use mockall::automock;
use std::fs;
use std::path::Path;

/// Отправка уведомлений.
#[cfg_attr(test, automock)]
pub trait Notifier {
    /// Отправляет текст на адрес; `Err` — с причиной отказа.
    fn send(&self, address: &str, text: &str) -> Result<(), String>;
}

/// Календарь праздников.
#[cfg_attr(test, automock)]
pub trait Calendar {
    fn is_holiday(&self, day: u32) -> bool;
}

/// Задача 1. Отказ на одном адресе не мешает остальным.
pub fn delivered(notifier: &dyn Notifier, addresses: &[&str], text: &str) -> usize {
    addresses
        .iter()
        .filter(|address| notifier.send(address, text).is_ok())
        .count()
}

/// Задача 2. Возврат из цикла останавливает отправки на первом отказе.
pub fn notify_until_failure(
    notifier: &dyn Notifier,
    addresses: &[&str],
    text: &str,
) -> Result<usize, String> {
    let mut sent = 0;
    for address in addresses {
        if let Err(error) = notifier.send(address, text) {
            return Err(error);
        }
        sent += 1;
    }
    Ok(sent)
}

/// Задача 3.
pub fn working_days(calendar: &dyn Calendar, days: &[u32]) -> Vec<u32> {
    days.iter()
        .copied()
        .filter(|day| !calendar.is_holiday(*day))
        .collect()
}

/// Задача 4. Гарантия задачи позволяет обойтись без счётчика попыток.
pub fn first_working_day(calendar: &dyn Calendar, from: u32) -> u32 {
    let mut day = from;
    while calendar.is_holiday(day) {
        day += 1;
    }
    day
}

/// Задача 5 со звёздочкой. Всё собирается в строку до записи,
/// поэтому при ошибке чтения файл результата не создаётся.
pub fn merge_files(dir: &Path, names: &[&str], output: &str) -> std::io::Result<usize> {
    let mut text = String::new();
    for name in names {
        text.push_str(&fs::read_to_string(dir.join(name))?);
    }
    fs::write(dir.join(output), text)?;
    Ok(names.len())
}

#[cfg(test)]
#[path = "../lesson_03_tests.rs"]
mod tests;
