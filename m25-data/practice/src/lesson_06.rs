//! Задачи урока 25.6. «Rust внутри Python».
//!
//! Проверка из папки `practice`: `cargo test lesson_06`.
//!
//! GIL и сборка — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Части pyo3.
#[allow(unused_variables)]
pub fn pyo3_part(part: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Отпускание GIL.
#[allow(unused_variables)]
pub fn should_release_gil(work_ms: u32, threshold_ms: u32) -> bool {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Пакетная сборка.
#[allow(unused_variables)]
pub fn maturin_stage(stage: &str) -> &'static str {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Ускорение Python.
#[allow(unused_variables)]
pub fn speedup_reason(part_moved: &str) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Отчёт ускорения.
#[allow(unused_variables)]
pub fn speedup_report(python_ms: u64, rust_ms: u64) -> String {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_06_tests.rs"]
mod tests;
