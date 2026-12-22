//! Практические задачи экзамена Модуля 26. Дипломный проект.
//!
//! Проверка из папки `practice`: `cargo test exam`.
//!
//! Задачи — каркас диплома: план, гейт, отчёт защиты, приёмка.
//! Эталонные решения: `cargo test --features solutions exam`.

/// Задача 1. План диплома.
pub fn capstone_plan() -> Vec<&'static str> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Гейт диплома.
#[allow(unused_variables)]
pub fn capstone_gate(tests: bool, docs: bool, adr: bool, demo: bool) -> Vec<String> {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Отчёт защиты.
#[allow(unused_variables)]
pub fn defense_report(question: &str, adr: u32) -> String {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4 со звёздочкой. Приёмка диплома.
#[allow(unused_variables)]
pub fn capstone_score(
    design: bool,
    development: bool,
    release: bool,
    defense: bool,
) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
