//! Тесты к практическим задачам экзамена Модуля 23.

use super::*;

#[test]
fn write_call_count_rounds_up() {
    assert_eq!(write_call_count(4096, 1024), 4);
    assert_eq!(write_call_count(4097, 1024), 5);
    assert_eq!(write_call_count(100, 0), 0);
}

#[test]
fn mode_describes_permissions() {
    assert_eq!(mode_describes(0o600), "только владелец");
    assert_eq!(mode_describes(0o644), "владелец пишет, все читают");
    assert_eq!(mode_describes(0o755), "нестандартный режим");
}

#[test]
fn split_stages_counts_pipes() {
    assert_eq!(split_stages("sort | uniq -c"), 2);
    assert_eq!(split_stages("echo"), 1);
    assert_eq!(split_stages(""), 0);
    assert_eq!(split_stages("sort || uniq"), 2);
}

#[test]
fn read_timeout_ok_uses_deadline() {
    assert!(read_timeout_ok(500, 100));
    assert!(read_timeout_ok(500, 500));
    assert!(!read_timeout_ok(500, 800));
}
