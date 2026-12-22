//! Эталонные решения задач урока 25.6. «Rust внутри Python».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_06`.

/// Задача 1. Части pyo3.
pub fn pyo3_part(part: &str) -> &'static str {
    match part {
        "function" => "#[pyfunction]: функция в Python",
        "class" => "#[pyclass]: тип в Python",
        "module" => "#[pymodule]: пакет",
        "gil" => "GIL: замок интерпретатора",
        _ => "часть не описана",
    }
}

/// Задача 2. Отпускание GIL.
pub fn should_release_gil(work_ms: u32, threshold_ms: u32) -> bool {
    work_ms > threshold_ms
}

/// Задача 3. Пакетная сборка.
pub fn maturin_stage(stage: &str) -> &'static str {
    match stage {
        "develop" => "maturin develop: локальное тестирование",
        "build" => "maturin build: wheel-файл",
        "publish" => "maturin publish: в PyPI",
        _ => "стадия не описана",
    }
}

/// Задача 4. Ускорение Python.
pub fn speedup_reason(part_moved: &str) -> &'static str {
    match part_moved {
        "loop" => "горячий цикл → Rust: нативный код",
        "gil" => "GIL отпущен: потоки Python свободны",
        "both" => "оба эффекта",
        _ => "причина не описана",
    }
}

/// Задача 5 со звёздочкой. Отчёт ускорения.
pub fn speedup_report(python_ms: u64, rust_ms: u64) -> String {
    if rust_ms == 0 {
        return String::from("мгновенно");
    }
    let speedup = python_ms as f64 / rust_ms as f64;
    format!("ускорение: {:.1}x", (speedup * 10.0).round() / 10.0)
}

#[cfg(test)]
#[path = "../lesson_06_tests.rs"]
mod tests;
