//! Задачи урока 1.7. Форматирование и первые тесты.
//!
//! Проверка из папки `practice`: `cargo test lesson_07`.

/// Задача 1. Приветствие.
///
/// Функция получает имя. Верните строку вида `Привет, имя!`.
///
/// Пример: `greeting("Мария")` возвращает `"Привет, Мария!"`.
#[allow(unused_variables)]
pub fn greeting(name: &str) -> String {
    // TODO: реализуйте функцию
    todo!()
}

/// Задача 2. Цена с двумя знаками.
///
/// Верните строку с двумя знаками после точки и словом «руб.».
///
/// Пример: `price_label(149.9)` возвращает `"149.90 руб."`.
#[allow(unused_variables)]
pub fn price_label(amount: f64) -> String {
    // TODO: реализуйте функцию
    todo!()
}

/// Задача 3. Число в колонке.
///
/// Верните число в виде строки шириной 4, выровненной по правому краю.
///
/// Пример: `padded(7)` возвращает `"   7"`, `padded(1234)` — `"1234"`.
#[allow(unused_variables)]
pub fn padded(number: u32) -> String {
    // TODO: реализуйте функцию
    todo!()
}

/// Задача 4. Двоичная запись.
///
/// Верните двоичную запись числа в виде строки.
///
/// Пример: `binary(5)` возвращает `"101"`.
#[allow(unused_variables)]
pub fn binary(number: u8) -> String {
    // TODO: реализуйте функцию
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_07_tests.rs"]
mod tests;
