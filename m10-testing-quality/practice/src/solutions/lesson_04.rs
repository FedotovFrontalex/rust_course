//! Эталонные решения задач урока 10.4.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_04`.

/// Задача 1. Остаток от деления переводит любой сдвиг в диапазон 0..26.
pub fn shift(text: &str, shift: u8) -> String {
    let shift = shift % 26;
    text.chars()
        .map(|character| {
            if character.is_ascii_lowercase() {
                ((character as u8 - b'a' + shift) % 26 + b'a') as char
            } else if character.is_ascii_uppercase() {
                ((character as u8 - b'A' + shift) % 26 + b'A') as char
            } else {
                character
            }
        })
        .collect()
}

/// Задача 2.
pub fn add_unique(values: &mut Vec<u32>, value: u32) -> bool {
    if values.contains(&value) {
        false
    } else {
        values.push(value);
        true
    }
}

/// Задача 3. `get` сам отвечает `None` для пустого списка.
pub fn middle_value(sorted: &[i32]) -> Option<i32> {
    sorted.get(sorted.len() / 2).copied()
}

/// Задача 4.
pub fn slugify(title: &str) -> String {
    title.replace(' ', "-").to_lowercase()
}

/// Задача 5 со звёздочкой. Серии одинаковых символов считаются подряд;
/// последняя серия дописывается после цикла.
pub fn rle_encode(text: &str) -> String {
    let mut encoded = String::new();
    let mut current = None;
    let mut count = 0;
    for character in text.chars() {
        if Some(character) == current {
            count += 1;
        } else {
            if let Some(previous) = current {
                encoded.push_str(&format!("{count}{previous}"));
            }
            current = Some(character);
            count = 1;
        }
    }
    if let Some(previous) = current {
        encoded.push_str(&format!("{count}{previous}"));
    }
    encoded
}

/// Задача 5 со звёздочкой. Цифры накапливаются до первой буквы;
/// нулевое число и лишние цифры в конце — ошибки записи.
pub fn rle_decode(text: &str) -> Option<String> {
    let mut decoded = String::new();
    let mut number = String::new();
    for character in text.chars() {
        if character.is_ascii_digit() {
            number.push(character);
        } else {
            let count: usize = number.parse().ok()?;
            if count == 0 {
                return None;
            }
            for _ in 0..count {
                decoded.push(character);
            }
            number.clear();
        }
    }
    if number.is_empty() {
        Some(decoded)
    } else {
        None
    }
}

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;
