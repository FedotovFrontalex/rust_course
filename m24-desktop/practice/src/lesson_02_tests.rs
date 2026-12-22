//! Тесты к задачам урока 24.2. «egui».

use super::*;

#[test]
fn widget_role_names_widgets() {
    assert_eq!(widget_role("button"), "кнопка с флагом clicked");
    assert_eq!(widget_role("label"), "статический текст");
    assert_eq!(widget_role("text_edit"), "поле ввода над &mut String");
    assert_eq!(widget_role("checkbox"), "флажок над &mut bool");
    assert_eq!(widget_role("slider"), "виджет не описан");
}

#[test]
fn add_two_adds_both_notes() {
    let mut notes = Notes::new();
    assert_eq!(add_two(&mut notes, "первая", "вторая"), 2);
    assert_eq!(notes.notes().len(), 2);
}

#[test]
fn draft_valid_rejects_blank() {
    assert!(draft_valid("  текст "));
    assert!(!draft_valid("   "));
    assert!(!draft_valid(""));
}

#[test]
fn frames_per_second_rounds_to_one_digit() {
    let fps = frames_per_second(16.6);
    assert!((fps - 60.2).abs() < 0.05);
    assert_eq!(frames_per_second(0.0), 0.0);
}

#[test]
fn cached_count_reuses_result() {
    let mut cache = None;
    let text = "раз два три четыре";
    let first = cached_count(text, &mut cache);
    let second = cached_count(text, &mut cache);
    assert_eq!(first, 4);
    assert_eq!(second, 4);
    assert_eq!(cache.as_ref().map(|(text, _)| text.as_str()), Some(text));
    let other = cached_count("раз два", &mut cache);
    assert_eq!(other, 2);
}
