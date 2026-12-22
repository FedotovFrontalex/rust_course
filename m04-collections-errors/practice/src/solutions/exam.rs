//! Эталонные решения практических задач экзамена по модулю 4.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.

use std::collections::HashMap;

/// Задача 1.
pub fn unique_in_order(values: &[i32]) -> Vec<i32> {
    let mut unique = Vec::new();
    for &value in values {
        if !unique.contains(&value) {
            unique.push(value);
        }
    }
    unique
}

/// Телефонная книга: имя — номер телефона.
pub struct PhoneBook {
    entries: HashMap<String, String>,
}

impl PhoneBook {
    /// Задача 2.
    pub fn new() -> Self {
        PhoneBook {
            entries: HashMap::new(),
        }
    }

    /// Задача 2.
    pub fn add(&mut self, name: String, phone: String) -> bool {
        if self.entries.contains_key(&name) {
            return false;
        }
        self.entries.insert(name, phone);
        true
    }

    /// Задача 2.
    pub fn lookup(&self, name: &str) -> Option<&str> {
        match self.entries.get(name) {
            Some(phone) => Some(phone.as_str()),
            None => None,
        }
    }

    /// Задача 2.
    pub fn remove(&mut self, name: &str) -> bool {
        self.entries.remove(name).is_some()
    }
}

/// Задача 3.
pub fn sum_lines(text: &str) -> Result<i32, String> {
    let mut sum = 0;
    let mut number = 1;
    for line in text.lines() {
        if line.trim().is_empty() {
            number += 1;
            continue;
        }
        let Ok(value) = line.trim().parse::<i32>() else {
            return Err(format!("строка {} — не число", number));
        };
        sum += value;
        number += 1;
    }
    Ok(sum)
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
