//! Задачи урока 25.5. «DataFusion».
//!
//! Проверка из папки `practice`: `cargo test lesson_05`.
//!
//! Стадии запросов и UDF — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Жизненный цикл запроса.
#[allow(unused_variables)]
pub fn query_stage(stage: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Регистрация таблицы.
#[allow(unused_variables)]
pub fn table_registration(source: &str) -> &'static str {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Проверка плана.
#[allow(unused_variables)]
pub fn plan_pushes_filter(plan_lines: &[&str]) -> bool {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. SQL или Polars.
#[allow(unused_variables)]
pub fn engine_choice(consumer: &str) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. UDF-сигнатура.
#[allow(unused_variables)]
pub fn udf_signature(name: &str, arity: usize) -> String {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_05_tests.rs"]
mod tests;
