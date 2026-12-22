//! Тесты к задачам урока 24.1. «Обзор GUI в Rust».

use super::*;

#[test]
fn ui_model_names_frameworks() {
    assert_eq!(ui_model("immediate"), "egui: интерфейс каждый кадр");
    assert_eq!(ui_model("retained"), "iced и Slint: дерево + сообщения");
    assert_eq!(ui_model("css"), "модель не описана");
}

#[test]
fn foundation_layer_names_crate() {
    assert_eq!(foundation_layer("window"), "winit: окно и события");
    assert_eq!(foundation_layer("render"), "wgpu: рендеринг");
    assert_eq!(foundation_layer("sound"), "слой не описан");
}

#[test]
fn counter_round_returns_two() {
    let mut counter = Counter::new();
    assert_eq!(counter_round(&mut counter), 2);
    assert_eq!(counter.value(), 2);
}

#[test]
fn framework_choice_by_criteria() {
    assert_eq!(framework_choice(&["immediate"]), "egui");
    assert_eq!(framework_choice(&["elm"]), "iced");
    assert_eq!(framework_choice(&["markup"]), "Slint или Tauri");
    assert_eq!(framework_choice(&["hype"]), "критерий не описан");
}

#[test]
fn bump_limited_rejects_over_limit() {
    let mut counter = Counter::new();
    assert_eq!(bump_limited(&mut counter, 2), Ok(1));
    assert_eq!(bump_limited(&mut counter, 2), Ok(2));
    assert_eq!(
        bump_limited(&mut counter, 2),
        Err(LimitError::Reached { limit: 2 })
    );
}
