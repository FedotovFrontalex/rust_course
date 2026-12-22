//! Тесты к задачам урока 24.5. «Tauri».

use super::*;

#[test]
fn tauri_part_names_parts() {
    assert_eq!(tauri_part("webview"), "интерфейс: HTML/JS/CSS");
    assert_eq!(tauri_part("core"), "ядро: логика и системный доступ");
    assert_eq!(tauri_part("command"), "IPC-вызов Rust из JS");
    assert_eq!(tauri_part("event"), "двусторонние события");
    assert_eq!(tauri_part("widget"), "часть не описана");
}

#[test]
fn command_shape_builds_invocations() {
    assert_eq!(command_shape("read_notes", &[]), "invoke('read_notes')");
    let args = [("text", "привет")];
    assert_eq!(
        command_shape("add_note", &args),
        "invoke('add_note', { text: привет })"
    );
}

#[test]
fn permission_granted_gates_requests() {
    let allowed = ["read_notes"];
    assert_eq!(permission_granted(&allowed, "read_notes"), "разрешено");
    assert_eq!(
        permission_granted(&allowed, "delete_all"),
        "запрещено: не в capabilities"
    );
    assert_eq!(
        permission_granted(&[], "read_notes"),
        "запрещено: по умолчанию ничего"
    );
}

#[test]
fn app_size_compares_with_electron() {
    assert_eq!(app_size(true), "единицы МБ");
    assert_eq!(app_size(false), "десятки–сотни МБ");
}

#[test]
fn event_flow_maps_directions() {
    assert_eq!(event_flow("core", "webview"), "Rust -> JS: emit");
    assert_eq!(event_flow("webview", "core"), "JS -> Rust: emit_to");
    assert_eq!(event_flow("webview", "webview"), "направление не описано");
}
