//! Тесты к задачам урока 23.2. «Файлы и дескрипторы».

use super::*;

#[test]
fn open_mode_prefers_append() {
    assert_eq!(open_mode(false, false, true), "append");
    assert_eq!(open_mode(false, true, false), "truncate");
    assert_eq!(open_mode(true, false, false), "create");
    assert_eq!(open_mode(false, false, false), "read");
    assert_eq!(open_mode(true, true, true), "append");
}

#[test]
fn create_result_resolves_race() {
    assert_eq!(create_result(false), "файл создан");
    assert_eq!(create_result(true), "уже существует");
}

#[test]
fn mode_describes_permissions() {
    assert_eq!(mode_describes(0o600), "только владелец");
    assert_eq!(mode_describes(0o644), "владелец пишет, все читают");
    assert_eq!(mode_describes(0o777), "все могут всё: пересмотреть");
    assert_eq!(mode_describes(0o755), "нестандартный режим");
}

#[test]
fn walk_depth_limit_gates_entries() {
    assert_eq!(walk_depth_limit(2, 1), "входит");
    assert_eq!(walk_depth_limit(2, 2), "входит");
    assert_eq!(walk_depth_limit(2, 3), "пропущено");
}

#[test]
fn event_summary_counts_creates_and_modifies() {
    let events = ["create", "modify", "create", "delete"];
    assert_eq!(event_summary(&events), "создано: 2, изменено: 1");
    assert_eq!(event_summary(&[]), "создано: 0, изменено: 0");
}
