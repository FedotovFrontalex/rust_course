//! Тесты к задачам урока 25.3. «Форматы данных».

use super::*;

#[test]
fn format_for_matches_tasks() {
    assert_eq!(format_for("analytics"), "Parquet");
    assert_eq!(format_for("api"), "JSON");
    assert_eq!(format_for("people"), "CSV");
    assert_eq!(format_for("ipc"), "Arrow IPC");
    assert_eq!(format_for("stream"), "формат не выбран");
}

#[test]
fn format_model_splits_line_column() {
    assert_eq!(format_model("parquet"), "колоночный");
    assert_eq!(format_model("arrow"), "колоночный");
    assert_eq!(format_model("csv"), "строчный");
    assert_eq!(format_model("json"), "строчный");
    assert_eq!(format_model("xml"), "формат не описан");
}

#[test]
fn is_analytical_needs_all_flags() {
    assert!(is_analytical(true, true, true));
    assert!(!is_analytical(false, true, true));
    assert!(!is_analytical(true, false, true));
    assert!(!is_analytical(true, true, false));
}

#[test]
fn format_by_extension_matches() {
    assert_eq!(format_by_extension(".csv"), "CSV");
    assert_eq!(format_by_extension(".json"), "JSON");
    assert_eq!(format_by_extension(".parquet"), "Parquet");
    assert_eq!(format_by_extension(".arrow"), "Arrow IPC");
    assert_eq!(format_by_extension(".xlsx"), "неизвестное расширение");
}

#[test]
fn compression_for_matches_use_case() {
    assert_eq!(compression_for("archive"), "zstd: сильное сжатие");
    assert_eq!(compression_for("queries"), "snappy: быстрая распаковка");
    assert_eq!(compression_for("raw"), "без сжатия");
    assert_eq!(compression_for("stream"), "кодек не выбран");
}
