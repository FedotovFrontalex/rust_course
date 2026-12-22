//! Тесты к задачам урока 4.3.

use super::*;

#[test]
fn parse_all_reads_numbers() {
    assert_eq!(parse_all("10 20 30"), Some(vec![10, 20, 30]));
}

#[test]
fn parse_all_accepts_empty_line() {
    assert_eq!(parse_all(""), Some(Vec::new()));
}

#[test]
fn parse_all_rejects_non_number() {
    assert_eq!(parse_all("10 тридцать"), None);
}

#[test]
fn normalize_spaces_squeezes_gaps() {
    assert_eq!(normalize_spaces("  кот   пёс  кит "), "кот пёс кит");
    assert_eq!(normalize_spaces("одно"), "одно");
}

#[test]
fn normalize_spaces_returns_empty_for_spaces_only() {
    assert_eq!(normalize_spaces("   "), "");
}

#[test]
fn short_name_returns_last_component() {
    assert_eq!(short_name("src/main.rs"), Some("main.rs"));
    assert_eq!(short_name("notes.txt"), Some("notes.txt"));
}

#[test]
fn short_name_rejects_empty_component() {
    assert_eq!(short_name("src/"), None);
    assert_eq!(short_name(""), None);
}

#[test]
fn clean_line_trims_and_copies() {
    assert_eq!(clean_line("  привет  "), Some(String::from("привет")));
}

#[test]
fn clean_line_rejects_empty_input() {
    assert_eq!(clean_line("   "), None);
}

#[test]
fn parse_name_age_splits_name_and_number() {
    assert_eq!(
        parse_name_age("Мария 30"),
        Some((String::from("Мария"), 30))
    );
    assert_eq!(
        parse_name_age("  Борис 22 "),
        Some((String::from("Борис"), 22))
    );
}

#[test]
fn parse_name_age_rejects_bad_input() {
    assert_eq!(parse_name_age("Вера"), None);
    assert_eq!(parse_name_age("Вера много"), None);
}
