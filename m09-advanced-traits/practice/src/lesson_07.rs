//! Задачи урока 9.7. Чтение сложных сигнатур.
//!
//! Проверка из папки `practice`: `cargo test lesson_07`.

use std::collections::{HashMap, HashSet};

/// Задача 1. Числа из тех строк, которые разбираются.
///
/// Пример: «12», «кот», «7», «-3» дают `[12, 7, -3]`.
#[allow(unused_variables)]
pub fn parse_all(lines: &[&str]) -> Vec<i32> {
    // TODO: решите задачу 1
    todo!()
}

/// Задача 2. Значение по ключу; заимствование из карты.
#[allow(unused_variables)]
pub fn lookup<'a>(table: &'a HashMap<String, i32>, key: &str) -> Option<&'a i32> {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. Множество без повторов.
#[allow(unused_variables)]
pub fn to_set(words: Vec<String>) -> HashSet<String> {
    // TODO: решите задачу 3
    todo!()
}

/// Задача 4. Заменяет строку в слоте и возвращает прежнюю.
#[allow(unused_variables)]
pub fn swap_out(slot: &mut String, new: String) -> String {
    // TODO: решите задачу 4
    todo!()
}

/// Задача 5 со звёздочкой. Суммы окон заданной длины.
///
/// Пример: `[1, 2, 3, 4]` при длине 2 дают `[3, 5, 7]`.
#[allow(unused_variables)]
pub fn windows_total(values: &[u32], size: usize) -> Vec<u32> {
    // TODO: решите задачу 5
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_07_tests.rs"]
mod tests;
