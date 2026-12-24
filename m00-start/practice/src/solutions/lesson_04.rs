//! Эталонные решения задач урока 0.4. Повседневные инструменты.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_04`.

/// Задача 1. Точка с запятой поставлена.
pub fn first_version_year() -> i32 {
    let year = 2015;
    year
}

/// Задача 2. Опечатка исправлена: имя переменной совпадает.
pub fn language() -> &'static str {
    let language = "Rust";
    language
}

/// Задача 3. Возвращено число, а не текст: кавычек нет.
pub fn answer() -> i32 {
    42
}

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;
