//! Эталонные решения практических задач экзамена Модуля 18.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.

/// Запись парсера для задачи 4.
#[derive(Debug, PartialEq, Clone)]
pub struct Entry {
    pub key: String,
    pub value: String,
}

/// Задача 1. Линейный поиск: номер первого вхождения в неотсортированных данных.
pub fn linear_search(data: &[u32], needle: u32) -> Option<usize> {
    data.iter().position(|value| value == &needle)
}

/// Задача 1. Бинарный поиск в отсортированных данных.
pub fn binary_search(sorted: &[u32], needle: u32) -> Option<usize> {
    sorted.binary_search(&needle).ok()
}

/// Задача 2. Сборка строк с ёмкостью: буфер выделяется один раз заранее.
pub fn build_output(n: usize) -> String {
    let mut result = String::with_capacity(n * 20);
    for i in 0..n {
        result.push_str("строка ");
        result.push_str(&i.to_string());
        result.push('\n');
    }
    result
}

/// Задача 3. Порядок полей для сравнения.
#[derive(Debug, PartialEq)]
#[repr(C)]
pub struct Wide {
    pub flag: bool,
    pub number: u64,
    pub flag2: bool,
}

/// Задача 3: `u64` первым — оба `bool` идут подряд, padding меньше.
#[derive(Debug, PartialEq)]
#[repr(C)]
pub struct Tight {
    pub number: u64,
    pub flag: bool,
    pub flag2: bool,
}

/// Задача 4. Совпадение результатов двух версий парсера.
pub fn results_match(a: &[Entry], b: &[Entry]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(first, second)| {
            first.key == second.key && first.value == second.value
        })
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
