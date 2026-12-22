//! Эталонные решения задач урока 4.5.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_05`.

/// Задача 1.
pub fn safe_divide(dividend: i32, divisor: i32) -> Result<i32, String> {
    if divisor == 0 {
        return Err(String::from("деление на ноль"));
    }
    Ok(dividend / divisor)
}

/// Задача 2.
pub fn parse_age(text: &str) -> Result<u8, String> {
    let number = text
        .trim()
        .parse::<i32>()
        .map_err(|error| format!("не число: {}", error))?;
    if number < 0 || number > 150 {
        return Err(String::from("возраст вне диапазона"));
    }
    Ok(number as u8)
}

/// Задача 3.
pub fn first_number(texts: &[&str]) -> Result<i32, String> {
    for &text in texts {
        if let Ok(number) = text.parse::<i32>() {
            return Ok(number);
        }
    }
    Err(String::from("нет чисел"))
}

/// Задача 4.
pub fn port_from(text: &str) -> u16 {
    text.trim().parse::<u16>().unwrap_or(8080)
}

/// Задача 5.
pub fn parse_pair(text: &str) -> Result<(i32, i32), String> {
    let Some((first, second)) = text.trim().split_once(' ') else {
        return Err(String::from("нет пробела"));
    };
    let Ok(first) = first.parse::<i32>() else {
        return Err(String::from("первое число не разобрано"));
    };
    let Ok(second) = second.parse::<i32>() else {
        return Err(String::from("второе число не разобрано"));
    };
    Ok((first, second))
}

#[cfg(test)]
#[path = "../lesson_05_tests.rs"]
mod tests;
