//! Задачи урока 18.7. «Разбор случая».
//!
//! Проверка из папки `practice`: `cargo test lesson_07`.
//!
//! Подсчёт слов с префиксом — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Подсчёт слов с префиксом.
#[allow(unused_variables)]
pub fn count_prefixed(text: &str, prefix: &str) -> usize {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Быстрая версия с байтовым сравнением.
#[allow(unused_variables)]
pub fn count_prefixed_fast(text: &str, prefix: &str) -> usize {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Подсчёт уникальных слов.
#[allow(unused_variables)]
pub fn count_unique(text: &str) -> usize {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Сравнение версий.
#[allow(unused_variables)]
pub fn same_results(text: &str, prefix: &str) -> bool {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Быстрый поиск максимума по префиксу.
#[allow(unused_variables)]
pub fn longest_prefixed<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_07_tests.rs"]
mod tests;
