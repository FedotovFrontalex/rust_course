//! Эталонные решения задач урока 15.4. «Повседневные задачи».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_04`.

use std::sync::LazyLock;

use bytes::{Buf, BufMut, Bytes, BytesMut};
use rand::Rng;
use rand::seq::IndexedRandom;
use regex::Regex;
use time::Date;
use time::Weekday;
use time::macros::format_description;
use uuid::Uuid;

/// Шаблон адреса IPv4 (задача 1).
static IP: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(?:[0-9]{1,3}\.){3}[0-9]{1,3}\b").unwrap());

/// Задача 1. Находит в тексте все адреса IPv4.
pub fn ip_addresses(text: &str) -> Vec<&str> {
    IP.find_iter(text).map(|found| found.as_str()).collect()
}

/// Задача 2. Называет по-русски день недели даты вида `2026-12-21`.
pub fn weekday_ru(text: &str) -> Option<&'static str> {
    let format = format_description!("[year]-[month]-[day]");
    let weekday = Date::parse(text, &format).ok()?.weekday();
    Some(match weekday {
        Weekday::Monday => "понедельник",
        Weekday::Tuesday => "вторник",
        Weekday::Wednesday => "среда",
        Weekday::Thursday => "четверг",
        Weekday::Friday => "пятница",
        Weekday::Saturday => "суббота",
        Weekday::Sunday => "воскресенье",
    })
}

/// Задача 3. Первые восемь цифр UUID строчными буквами.
pub fn short_id(text: &str) -> Option<String> {
    let id = Uuid::try_parse(text).ok()?;
    Some(id.simple().to_string()[..8].to_lowercase())
}

/// Задача 4. Возвращает `count` разных участников в случайном порядке.
pub fn lottery<'a>(rng: &mut impl Rng, participants: &[&'a str], count: usize) -> Vec<&'a str> {
    participants.sample(rng, count).copied().collect()
}

/// Задача 5 со звёздочкой. Упаковывает текст в кадр «длина, байты».
pub fn encode_frame(text: &str) -> Bytes {
    let mut frame = BytesMut::new();
    frame.put_u32(text.len() as u32);
    frame.put_slice(text.as_bytes());
    frame.freeze()
}

/// Задача 5 со звёздочкой. Читает один кадр из начала буфера.
pub fn decode_frame(frame: &mut Bytes) -> Option<String> {
    if frame.remaining() < 4 {
        return None;
    }
    let length = frame.get_u32() as usize;
    if length > frame.remaining() {
        return None;
    }
    let payload = frame.copy_to_bytes(length);
    Some(String::from_utf8(payload.to_vec()).ok()?)
}

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;
