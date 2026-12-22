//! Задачи урока 18.2. «Профилирование».
//!
//! Проверка из папки `practice`: `cargo test lesson_02`.
//!
//! Подсчёт аллокаций и сортировка — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Подсчёт аллокаций строками.
#[allow(unused_variables)]
pub fn count_string_allocs(n: usize) -> Vec<String> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Переиспользование буфера.
#[allow(unused_variables)]
pub fn build_output(n: usize) -> String {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Поиск в данных.
#[allow(unused_variables)]
pub fn find_duplicates(data: &[u32]) -> Vec<u32> {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Сортировка выбором.
#[allow(unused_variables)]
pub fn selection_sort(data: &mut [u32]) {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Подсчёт байт для сериализации.
#[allow(unused_variables)]
pub fn total_serialized_size(items: &[String]) -> usize {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_02_tests.rs"]
mod tests;
