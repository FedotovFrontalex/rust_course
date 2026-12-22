//! Эталонные решения задач урока 4.6.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_06`.

/// Задача 1.
pub fn grade(points: i32) -> Result<&'static str, String> {
    if points < 0 || points > 100 {
        return Err(String::from("баллы вне диапазона от 0 до 100"));
    }
    if points < 60 {
        Ok("неудовлетворительно")
    } else if points < 75 {
        Ok("удовлетворительно")
    } else if points < 90 {
        Ok("хорошо")
    } else {
        Ok("отлично")
    }
}

/// Задача 2.
pub fn count_numbers(texts: &[&str]) -> usize {
    let mut count = 0;
    for text in texts {
        if text.parse::<i32>().is_ok() {
            count += 1;
        }
    }
    count
}

/// Задача 3.
pub fn sum_all(texts: &[&str]) -> Result<i32, String> {
    let mut sum = 0;
    let mut line = 1;
    for text in texts {
        let Ok(number) = text.parse::<i32>() else {
            return Err(format!("строка {} — не число", line));
        };
        sum += number;
        line += 1;
    }
    Ok(sum)
}

/// Задача 4.
pub fn nth_positive(numbers: &[i32], n: usize) -> Result<i32, String> {
    assert!(n > 0, "нумерация начинается с единицы, получено {}", n);
    let mut found = 0;
    for &number in numbers {
        if number > 0 {
            found += 1;
            if found == n {
                return Ok(number);
            }
        }
    }
    Err(format!("положительных чисел меньше, чем {}", n))
}

/// Задача 5.
pub fn parse_date(text: &str) -> Result<(u32, u32, u32), String> {
    let mut parts = Vec::new();
    for part in text.split('.') {
        parts.push(part);
    }
    if parts.len() != 3 {
        return Err(String::from("нужны три части: год, месяц, день"));
    }
    let year = parts[0]
        .parse::<u32>()
        .map_err(|error| format!("год не разобран: {}", error))?;
    let month = parts[1]
        .parse::<u32>()
        .map_err(|error| format!("месяц не разобран: {}", error))?;
    let day = parts[2]
        .parse::<u32>()
        .map_err(|error| format!("день не разобран: {}", error))?;
    if month < 1 || month > 12 {
        return Err(String::from("месяц вне диапазона от 1 до 12"));
    }
    if day < 1 || day > 31 {
        return Err(String::from("день вне диапазона от 1 до 31"));
    }
    Ok((year, month, day))
}

#[cfg(test)]
#[path = "../lesson_06_tests.rs"]
mod tests;
