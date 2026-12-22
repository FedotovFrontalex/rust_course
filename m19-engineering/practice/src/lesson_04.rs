//! Задачи урока 19.4. «CI/CD».
//!
//! Проверка из папки `practice`: `cargo test lesson_04`.
//!
//! Этапы и матрицы — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Этап шага CI.
#[allow(unused_variables)]
pub fn stage_for(step: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Число работ матрицы.
#[allow(unused_variables)]
pub fn matrix_job_count(oses: &[&str], toolchains: &[&str]) -> usize {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Имя артефакта релиза.
#[allow(unused_variables)]
pub fn release_asset_name(name: &str, version: &str, target: &str) -> String {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Блокирующие шаги.
#[allow(unused_variables)]
pub fn pipeline_ok(failed: &[&str]) -> bool {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Пропущенные шаги.
#[allow(unused_variables)]
pub fn pipeline_failures(required: &[&str], passed: &[&str]) -> Vec<String> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_04_tests.rs"]
mod tests;
