//! Тесты к задачам урока 24.7. «Архитектура и тестирование».

use super::*;

#[test]
fn layer_for_assigns_responsibilities() {
    assert_eq!(layer_for("render"), "интерфейс");
    assert_eq!(layer_for("validation"), "логика");
    assert_eq!(layer_for("clipboard"), "интеграция с ОС");
    assert_eq!(layer_for("wifi"), "слой не определён");
}

#[test]
fn test_kind_matches_layers() {
    assert_eq!(test_kind("logic"), "cargo test на ПК");
    assert_eq!(test_kind("ui"), "kittest: headless-дерево виджетов");
    assert_eq!(test_kind("hardware"), "руками: визуал и жесты");
    assert_eq!(test_kind("magic"), "слой не описан");
}

#[test]
fn frame_smooth_checks_budget() {
    assert_eq!(frame_smooth(16.0, 16.6), "плавно");
    assert_eq!(frame_smooth(25.0, 16.6), "пропуск кадров");
}

#[test]
fn frame_safe_separates_work() {
    assert_eq!(frame_safe("draw"), "в кадре: рисование состояния");
    assert_eq!(frame_safe("search"), "вне кадра: кеш и фоновая задача");
    assert_eq!(frame_safe("validate"), "вне кадра: логика");
    assert_eq!(frame_safe("magic"), "операция не описана");
}

#[test]
fn frame_budget_clamps_to_limit() {
    let light = [5.0, 8.0];
    assert_eq!(frame_budget(&light, 16.6), 13.0);
    let heavy = [10.0, 9.0];
    assert_eq!(frame_budget(&heavy, 16.6), 16.6);
    assert_eq!(frame_budget(&[], 16.6), 0.0);
}
