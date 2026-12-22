//! Тесты к практическим задачам экзамена Модуля 19.

use super::*;

#[test]
fn next_version_bumps_by_kind() {
    assert_eq!(next_version("1.2.3", true, false).expect("номер"), "2.0.0");
    assert_eq!(next_version("1.2.3", false, true).expect("номер"), "1.3.0");
    assert_eq!(next_version("1.2.3", false, false).expect("номер"), "1.2.4");
}

#[test]
fn bad_version_is_an_error() {
    assert!(next_version("один.2.3", true, false).is_err());
    assert!(next_version("1.2", true, false).is_err());
}

#[test]
fn tag_matches_version() {
    assert_eq!(tag_for("1.4.0"), "v1.4.0");
}

#[test]
fn changelog_entry_builds_section() {
    let changes = ["добавили parse_v2"];
    assert_eq!(
        changelog_entry("1.4.0", "2026-12-21", &changes),
        "## [1.4.0] — 2026-12-21\n- добавили parse_v2\n"
    );
}

#[test]
fn release_asset_name_joins_parts() {
    assert_eq!(
        release_asset_name("demo", "1.4.0", "x86_64-unknown-linux-musl"),
        "demo-1.4.0-x86_64-unknown-linux-musl.zip"
    );
}

#[test]
fn stop_sequence_names_signals() {
    assert_eq!(stop_sequence(10), "SIGTERM, ожидание 10 с, SIGKILL");
    assert_eq!(stop_sequence(3), "SIGTERM, ожидание 3 с, SIGKILL");
}
