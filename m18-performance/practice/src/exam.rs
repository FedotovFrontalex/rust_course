//! Практические задачи экзамена Модуля 18.
//!
//! Проверка из папки `practice`: `cargo test exam`.
//!
//! Поиск, сборка строк и раскладка структур — без сети и зависимостей.
//! Эталонные решения: `cargo test --features solutions exam`.

/// Запись парсера для задачи 4 — дана готовой.
#[derive(Debug, PartialEq, Clone)]
pub struct Entry {
    pub key: String,
    pub value: String,
}

/// Задача 1. Линейный поиск: номер первого вхождения в неотсортированных данных.
#[allow(unused_variables)]
pub fn linear_search(data: &[u32], needle: u32) -> Option<usize> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 1. Бинарный поиск в отсортированных данных.
#[allow(unused_variables)]
pub fn binary_search(sorted: &[u32], needle: u32) -> Option<usize> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Сборка строк с ёмкостью: `n` строк вида «строка {i}».
#[allow(unused_variables)]
pub fn build_output(n: usize) -> String {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Порядок полей для сравнения.
#[derive(Debug, PartialEq)]
#[repr(C)]
pub struct Wide {
    pub flag: bool,
    pub number: u64,
    pub flag2: bool,
}

/// Задача 3: `Tight` сейчас повторяет порядок `Wide` — переставьте поля,
/// чтобы `size_of::<Tight>()` стал меньше, чем у `Wide`.
#[derive(Debug, PartialEq)]
#[repr(C)]
pub struct Tight {
    pub flag: bool,
    pub number: u64,
    pub flag2: bool,
}

/// Задача 4. Совпадение результатов двух версий парсера.
#[allow(unused_variables)]
pub fn results_match(a: &[Entry], b: &[Entry]) -> bool {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
