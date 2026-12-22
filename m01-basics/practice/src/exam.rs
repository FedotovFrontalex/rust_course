//! Практические задачи экзамена по модулю 1.
//!
//! Проверка из папки `practice`: `cargo test exam`.

/// Задача 1. FizzBuzz.
///
/// Функция получает число. Верните:
/// - `"FizzBuzz"`, если число делится и на 3, и на 5;
/// - `"Fizz"`, если оно делится только на 3;
/// - `"Buzz"`, если оно делится только на 5;
/// - само число в виде строки — в остальных случаях.
///
/// Пример: `fizz_buzz(15)` возвращает `"FizzBuzz"`, `fizz_buzz(7)` — `"7"`.
#[allow(unused_variables)]
pub fn fizz_buzz(n: u32) -> String {
    // TODO: решите задачу
    todo!()
}

/// Задача 2. Наибольшее из трёх.
///
/// Верните наибольшее из трёх чисел.
///
/// Пример: `max_of_three(1, 5, 3)` возвращает `5`.
#[allow(unused_variables)]
pub fn max_of_three(first: i32, second: i32, third: i32) -> i32 {
    // TODO: решите задачу
    todo!()
}

/// Задача 3. Сумма цифр.
///
/// Верните сумму цифр числа. Пользуйтесь делением и остатком, без строк.
///
/// Пример: `digit_sum(1234)` возвращает `10`, `digit_sum(0)` — `0`.
#[allow(unused_variables)]
pub fn digit_sum(n: u32) -> u32 {
    // TODO: решите задачу
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
