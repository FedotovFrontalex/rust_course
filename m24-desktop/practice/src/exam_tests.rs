//! Тесты к практическим задачам экзамена Модуля 24.

use super::*;

#[test]
fn ui_model_names_frameworks() {
    assert_eq!(ui_model("immediate"), "egui");
    assert_eq!(ui_model("retained"), "iced или Slint");
    assert_eq!(ui_model("css"), "модель не описана");
}

#[test]
fn add_valid_rejects_blank() {
    let mut store = Vec::new();
    assert!(add_valid(&mut store, "первая"));
    assert!(!add_valid(&mut store, "   "));
    assert!(!add_valid(&mut store, ""));
    assert_eq!(store.len(), 1);
}

#[test]
fn search_indices_is_case_insensitive() {
    let notes = vec![String::from("Первая заметка"), String::from("Вторая")];
    assert_eq!(search_indices(&notes, "замет"), vec![0]);
    assert_eq!(search_indices(&notes, "вторая"), vec![1]);
    assert!(search_indices(&notes, "нет").is_empty());
}

#[test]
fn frame_budget_clamps_to_limit() {
    let light = [5.0, 8.0];
    assert_eq!(frame_budget(&light, 16.6), 13.0);
    let heavy = [10.0, 9.0];
    assert_eq!(frame_budget(&heavy, 16.6), 16.6);
    assert_eq!(frame_budget(&[], 16.6), 0.0);
}
