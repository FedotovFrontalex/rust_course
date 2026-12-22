//! Задачи урока 6.5. Потребители.
//!
//! Проверка из папки `practice`: `cargo test lesson_05`.

/// Задача 1. Квадраты.
///
/// Верните вектор квадратов элементов среза. Используйте `map` и `collect`.
///
/// Пример: `[1, 2, 3]` даёт `[1, 4, 9]`.
#[allow(unused_variables)]
pub fn squares(values: &[i32]) -> Vec<i32> {
    // TODO: values.iter().map(|value| value * value).collect()
    todo!()
}

/// Задача 2. Среднее.
///
/// Верните среднее арифметическое элементов; для пустого среза — `None`.
/// Используйте `sum` и `len`.
///
/// Пример: `[1.0, 2.0, 3.0, 4.0]` даёт `2.5`.
#[allow(unused_variables)]
pub fn average(values: &[f64]) -> Option<f64> {
    // TODO: let sum: f64 = values.iter().sum();
    todo!()
}

/// Задача 3. Соединение строк.
///
/// Склейте слова через разделитель. Используйте `fold` с аккумулятором `String`.
///
/// Пример: «кот» и «пёс» с разделителем `, ` дают «кот, пёс».
#[allow(unused_variables)]
pub fn join(words: &[&str], separator: &str) -> String {
    // TODO: words.iter().fold(String::new(), |acc, word| …)
    todo!()
}

/// Задача 4. По знаку.
///
/// Разложите числа на две группы: положительные и все остальные.
/// Используйте `partition`.
///
/// Пример: `[1, -2, 3, 0]` даёт `([1, 3], [-2, 0])`.
#[allow(unused_variables)]
pub fn split_signs(values: &[i32]) -> (Vec<i32>, Vec<i32>) {
    // TODO: values.iter().partition(|value| **value > 0)
    todo!()
}

/// Задача 5 со звёздочкой. Нарастающая сумма.
///
/// Верните нарастающую сумму: каждый элемент — сумма всех предыдущих и его самого.
/// Используйте `scan` и `collect`.
///
/// Пример: `[1, 2, 3, 4]` даёт `[1, 3, 6, 10]`.
#[allow(unused_variables)]
pub fn running_sums(values: &[i32]) -> Vec<i32> {
    // TODO: values.iter().scan(0, |total, value| { … }).collect()
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_05_tests.rs"]
mod tests;
