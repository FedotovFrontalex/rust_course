//! Эталонные решения задач урока 19.4. «CI/CD».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_04`.

/// Задача 1. Этап шага CI.
pub fn stage_for(step: &str) -> &'static str {
    match step {
        "fmt" => "стиль",
        "clippy" => "линтеры",
        "test" => "тесты",
        "build" => "сборка",
        _ => "неизвестный шаг",
    }
}

/// Задача 2. Число работ матрицы.
pub fn matrix_job_count(oses: &[&str], toolchains: &[&str]) -> usize {
    oses.len() * toolchains.len()
}

/// Задача 3. Имя артефакта релиза.
pub fn release_asset_name(name: &str, version: &str, target: &str) -> String {
    format!("{name}-{version}-{target}.zip")
}

/// Задача 4. Блокирующие шаги.
pub fn pipeline_ok(failed: &[&str]) -> bool {
    !failed
        .iter()
        .any(|step| matches!(*step, "fmt" | "clippy" | "test"))
}

/// Задача 5 со звёздочкой. Пропущенные шаги.
pub fn pipeline_failures(required: &[&str], passed: &[&str]) -> Vec<String> {
    required
        .iter()
        .filter(|step| !passed.contains(step))
        .map(|step| String::from(*step))
        .collect()
}

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;
