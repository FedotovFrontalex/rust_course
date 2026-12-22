//! Эталонные решения задач урока 4.7.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_07`.

use std::fs;

/// Задача 1.
pub fn validate_login(login: &str) -> Result<(), String> {
    if login.chars().count() < 3 {
        return Err(String::from("логин короче трёх символов"));
    }
    if login.contains(' ') {
        return Err(String::from("логин содержит пробел"));
    }
    Ok(())
}

/// Задача 2.
pub fn parse_record(line: &str) -> Result<(String, u8), String> {
    let Some((name, age)) = line.split_once(';') else {
        return Err(String::from("нет знака ;"));
    };
    let Ok(age) = age.parse::<u8>() else {
        return Err(format!("возраст не разобран: «{}»", age));
    };
    Ok((String::from(name), age))
}

/// Задача 3.
pub fn average(values: &[i32]) -> Result<f64, String> {
    if values.is_empty() {
        return Err(String::from("нет чисел"));
    }
    let mut sum = 0.0;
    for &value in values {
        sum += value as f64;
    }
    Ok(sum / values.len() as f64)
}

/// Задача 4.
pub fn total_bytes(paths: &[&str]) -> Result<usize, String> {
    let mut total = 0;
    for &path in paths {
        let Ok(bytes) = fs::read(path) else {
            return Err(format!("не удалось прочитать «{}»", path));
        };
        total += bytes.len();
    }
    Ok(total)
}

/// Задача 5.
pub fn load_numbers(path: &str) -> Result<Vec<i32>, String> {
    let Ok(text) = fs::read_to_string(path) else {
        return Err(format!("не удалось прочитать «{}»", path));
    };
    let mut numbers = Vec::new();
    let mut line_number = 1;
    for line in text.lines() {
        let Ok(number) = line.trim().parse::<i32>() else {
            return Err(format!("строка {} — не число", line_number));
        };
        numbers.push(number);
        line_number += 1;
    }
    Ok(numbers)
}

#[cfg(test)]
#[path = "../lesson_07_tests.rs"]
mod tests;
