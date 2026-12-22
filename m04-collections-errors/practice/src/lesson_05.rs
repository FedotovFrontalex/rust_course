//! Задачи урока 4.5. `Result<T, E>`.
//!
//! Проверка из папки `practice`: `cargo test lesson_05`.

/// Задача 1. Безопасное деление.
///
/// Верните `Ok` с частным; если делитель равен нулю —
/// `Err` со строкой «деление на ноль».
///
/// Пример: `safe_divide(10, 2)` даёт `Ok(5)`, `safe_divide(1, 0)` — отказ.
#[allow(unused_variables)]
pub fn safe_divide(dividend: i32, divisor: i32) -> Result<i32, String> {
    // TODO: if divisor == 0 { return Err(String::from("деление на ноль")); }
    todo!()
}

/// Задача 2. Возраст из текста.
///
/// Число от 0 до 150 — `Ok` с возрастом. Текст не разбирается — `Err` со
/// строкой, которая начинается словами «не число». Число вне диапазона —
/// строка «возраст вне диапазона».
///
/// Пример: «30» даёт `Ok(30)`, «151» — отказ по диапазону.
#[allow(unused_variables)]
pub fn parse_age(text: &str) -> Result<u8, String> {
    // TODO: let number = text.parse::<i32>().map_err(|error| format!(...))?;
    // TODO: проверьте диапазон и верните Ok(number as u8)
    todo!()
}

/// Задача 3. Первое число.
///
/// Верните `Ok` с первым текстом, который разбирается в `i32`.
/// Если такого нет — `Err` со строкой «нет чисел».
///
/// Пример: для «кот», «7», «9» результат — `Ok(7)`.
#[allow(unused_variables)]
pub fn first_number(texts: &[&str]) -> Result<i32, String> {
    // TODO: for &text in texts { if let Ok(number) = text.parse::<i32>() { return Ok(number); } }
    todo!()
}

/// Задача 4. Порт из текста.
///
/// Верните число из текста или 8080, если текст не разбирается.
///
/// Пример: «9000» даёт 9000, «много» даёт 8080.
#[allow(unused_variables)]
pub fn port_from(text: &str) -> u16 {
    // TODO: text.trim().parse::<u16>().unwrap_or(8080)
    todo!()
}

/// Задача 5 со звёздочкой. Два числа через пробел.
///
/// Текст вида «3 4» превратите в `Ok` с парой чисел. Иначе — `Err`
/// с описанием: «нет пробела», «первое число не разобрано»
/// или «второе число не разобрано».
///
/// Пример: «3 4» даёт `Ok((3, 4))`.
#[allow(unused_variables)]
pub fn parse_pair(text: &str) -> Result<(i32, i32), String> {
    // TODO: trim, затем split_once(' '), затем два разбора — через let … else
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_05_tests.rs"]
mod tests;
