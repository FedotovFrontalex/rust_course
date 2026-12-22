//! Тесты к задачам урока 24.6. «Интеграция с ОС».

use super::*;

#[test]
fn os_tool_names_instruments() {
    assert_eq!(os_tool("file"), "rfd: диалоги выбора файлов");
    assert_eq!(os_tool("clipboard"), "arboard: системный буфер");
    assert_eq!(os_tool("tray"), "системный трей: иконка и меню");
    assert_eq!(os_tool("a11y"), "accesskit: доступность");
    assert_eq!(os_tool("wifi"), "инструмент не описан");
}

#[test]
fn dialog_result_reports_cancellation() {
    assert_eq!(dialog_result(Some("notes.json")), "выбран: notes.json");
    assert_eq!(dialog_result(None), "отменено");
}

#[test]
fn filter_accepts_allowed_extensions() {
    assert!(filter_accepted("json", &["json", "md"]));
    assert!(!filter_accepted("exe", &["json", "md"]));
}

#[test]
fn layer_of_separates_layers() {
    assert_eq!(layer_of("clipboard"), "интеграция с ОС");
    assert_eq!(layer_of("file_dialog"), "интеграция с ОС");
    assert_eq!(layer_of("tray"), "интеграция с ОС");
    assert_eq!(layer_of("logic"), "логика приложения");
    assert_eq!(layer_of("validation"), "логика приложения");
    assert_eq!(layer_of("wifi"), "слой не определён");
}

#[test]
fn accessibility_ok_needs_real_label() {
    assert!(accessibility_ok("Сохранить"));
    assert!(!accessibility_ok("   "));
    assert!(!accessibility_ok(""));
}
