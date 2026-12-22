//! Задачи урока 10.1. Пирамида тестов.
//!
//! Проверка из папки `practice`: `cargo test lesson_01`.

/// Задача 1. Вид треугольника: «равносторонний», «равнобедренный»,
/// «разносторонний» или «не треугольник».
///
/// Примеры: `(3, 3, 3)` — равносторонний, `(1, 2, 10)` — не треугольник.
#[allow(unused_variables)]
pub fn triangle_kind(a: u32, b: u32, c: u32) -> &'static str {
    // TODO: решите задачу 1
    todo!()
}

/// Задача 2. Оценка по баллам; выше 100 баллов — `None`.
///
/// Примеры: 59 — «неудовлетворительно», 90 — «отлично».
#[allow(unused_variables)]
pub fn grade(score: u32) -> Option<&'static str> {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. Цена пересылки в рублях по весу в килограммах
/// и расстоянию в километрах.
///
/// Примеры: `(5, 1000)` даёт 100, `(7, 2000)` даёт 260.
#[allow(unused_variables)]
pub fn shipping_cost(weight: u32, distance: u32) -> u32 {
    // TODO: решите задачу 3
    todo!()
}

/// Задача 4. Високосный ли год.
#[allow(unused_variables)]
pub fn is_leap_year(year: u32) -> bool {
    // TODO: решите задачу 4
    todo!()
}

/// Задача 5 со звёздочкой. Римская запись числа от 1 до 3999;
/// вне диапазона — `None`.
///
/// Примеры: 9 даёт `Some("IX")`, 0 даёт `None`.
#[allow(unused_variables)]
pub fn roman(number: u32) -> Option<String> {
    // TODO: решите задачу 5
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_01_tests.rs"]
mod tests;
