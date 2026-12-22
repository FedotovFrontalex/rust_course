//! Тесты к задачам урока 25.6. «Rust внутри Python».

use super::*;

#[test]
fn pyo3_part_names_parts() {
    assert_eq!(pyo3_part("function"), "#[pyfunction]: функция в Python");
    assert_eq!(pyo3_part("class"), "#[pyclass]: тип в Python");
    assert_eq!(pyo3_part("module"), "#[pymodule]: пакет");
    assert_eq!(pyo3_part("gil"), "GIL: замок интерпретатора");
    assert_eq!(pyo3_part("wheel"), "часть не описана");
}

#[test]
fn should_release_gil_for_long_work() {
    assert!(should_release_gil(100, 50));
    assert!(!should_release_gil(10, 50));
}

#[test]
fn maturin_stage_names_stages() {
    assert_eq!(
        maturin_stage("develop"),
        "maturin develop: локальное тестирование"
    );
    assert_eq!(maturin_stage("build"), "maturin build: wheel-файл");
    assert_eq!(maturin_stage("publish"), "maturin publish: в PyPI");
    assert_eq!(maturin_stage("zip"), "стадия не описана");
}

#[test]
fn speedup_reason_describes_effects() {
    assert_eq!(speedup_reason("loop"), "горячий цикл → Rust: нативный код");
    assert_eq!(speedup_reason("gil"), "GIL отпущен: потоки Python свободны");
    assert_eq!(speedup_reason("both"), "оба эффекта");
    assert_eq!(speedup_reason("magic"), "причина не описана");
}

#[test]
fn speedup_report_rounds_to_one_digit() {
    assert_eq!(speedup_report(1000, 100), "ускорение: 10.0x");
    assert_eq!(speedup_report(100, 0), "мгновенно");
}
