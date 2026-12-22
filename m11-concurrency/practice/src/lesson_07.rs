//! Задачи урока 11.7. Параллелизм данных.
//!
//! Проверка из папки `practice`: `cargo test lesson_07`.
//! Начните с `use rayon::prelude::*;`.

/// Задача 1. Суммарная длина текстов в символах.
#[allow(unused_variables)]
pub fn total_length(texts: &[String]) -> usize {
    // TODO: решите задачу 1
    todo!()
}

/// Задача 2. Каждый текст в верхнем регистре; порядок сохраняется.
#[allow(unused_variables)]
pub fn upper_all(words: Vec<String>) -> Vec<String> {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. Слово с наибольшим числом символов.
#[allow(unused_variables)]
pub fn longest_word<'a>(words: &'a [&'a str]) -> Option<&'a str> {
    // TODO: решите задачу 3
    todo!()
}

/// Задача 4. Число строк, где не меньше `minimum` символов.
#[allow(unused_variables)]
pub fn long_lines(text: &str, minimum: usize) -> usize {
    // TODO: решите задачу 4
    todo!()
}

/// Задача 5 со звёздочкой. Сортировка по очкам (по убыванию),
/// при равных очках — по имени.
#[allow(unused_variables)]
pub fn sort_by_score(players: Vec<(String, u64)>) -> Vec<(String, u64)> {
    // TODO: решите задачу 5
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_07_tests.rs"]
mod tests;
