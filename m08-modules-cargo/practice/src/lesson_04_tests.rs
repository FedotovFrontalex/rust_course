//! Тесты к задачам урока 8.4.

use super::*;

#[test]
fn version_is_parsed_from_three_numbers() {
    assert_eq!(parse_version("1.4.2"), Some((1, 4, 2)));
    assert_eq!(parse_version("2.0.0"), Some((2, 0, 0)));
    assert_eq!(parse_version("1.4"), None);
    assert_eq!(parse_version("1.4.кат"), None);
    assert_eq!(parse_version(""), None);
}

#[test]
fn caret_rule_keeps_the_first_nonzero_number() {
    assert!(allows((1, 4, 2), (1, 9, 0)));
    assert!(allows((1, 4, 2), (1, 4, 2)));
    assert!(!allows((1, 4, 2), (2, 0, 0)));
    assert!(!allows((1, 4, 2), (1, 4, 1)));
    assert!(allows((0, 8, 0), (0, 8, 7)));
    assert!(!allows((0, 8, 0), (0, 9, 0)));
    assert!(allows((0, 0, 3), (0, 0, 3)));
    assert!(!allows((0, 0, 3), (0, 0, 4)));
}

#[test]
fn bump_kind_names_the_first_changed_number() {
    assert_eq!(bump_kind((1, 4, 2), (2, 0, 0)), "мажорная");
    assert_eq!(bump_kind((1, 4, 2), (1, 5, 0)), "минорная");
    assert_eq!(bump_kind((1, 4, 2), (1, 4, 3)), "патч");
    assert_eq!(bump_kind((1, 4, 2), (1, 4, 2)), "без изменений");
}

#[test]
fn dependency_kind_reads_the_section() {
    assert_eq!(dependency_kind("[dependencies]"), "везде");
    assert_eq!(dependency_kind("[dev-dependencies]"), "тесты и примеры");
    assert_eq!(dependency_kind("[build-dependencies]"), "сборочные скрипты");
    assert_eq!(dependency_kind("[package]"), "не зависимость");
}

#[test]
fn lock_status_says_what_to_do() {
    assert_eq!(lock_status((1, 4, 0), (1, 4, 2)), "подходит");
    assert_eq!(lock_status((1, 4, 0), (1, 3, 9)), "нужен cargo update");
    assert_eq!(lock_status((1, 4, 0), (2, 0, 0)), "поменяйте требование");
    assert_eq!(lock_status((0, 8, 0), (0, 9, 0)), "поменяйте требование");
}
