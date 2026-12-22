//! Задачи урока 15.4. «Повседневные задачи».
//!
//! Проверка из папки `practice`: `cargo test lesson_04`.
//!
//! Одна задача — один крейт: `regex`, `time`, `uuid`, `rand`, `bytes`.
//! Задача 5 — со звёздочкой.

use bytes::Bytes;
use rand::Rng;

/// Задача 1. Находит в тексте все адреса IPv4.
#[allow(unused_variables)]
pub fn ip_addresses(text: &str) -> Vec<&str> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Называет по-русски день недели даты вида `2026-12-21`.
#[allow(unused_variables)]
pub fn weekday_ru(text: &str) -> Option<&'static str> {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Первые восемь цифр UUID строчными буквами.
#[allow(unused_variables)]
pub fn short_id(text: &str) -> Option<String> {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Возвращает `count` разных участников в случайном порядке.
#[allow(unused_variables)]
pub fn lottery<'a>(rng: &mut impl Rng, participants: &[&'a str], count: usize) -> Vec<&'a str> {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Упаковывает текст в кадр «длина, байты».
#[allow(unused_variables)]
pub fn encode_frame(text: &str) -> Bytes {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

/// Задача 5 со звёздочкой. Читает один кадр из начала буфера.
#[allow(unused_variables)]
pub fn decode_frame(frame: &mut Bytes) -> Option<String> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_04_tests.rs"]
mod tests;
