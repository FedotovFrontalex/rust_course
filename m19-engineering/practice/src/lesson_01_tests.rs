//! Тесты к задачам урока 19.1. «Совместимость и версии».

use super::*;

#[test]
fn bump_version_picks_the_right_number() {
    assert_eq!(bump_version("1.2.3", true, false), "2.0.0");
    assert_eq!(bump_version("1.2.3", false, true), "1.3.0");
    assert_eq!(bump_version("1.2.3", false, false), "1.2.4");
}

#[test]
fn caret_requirement_gates_versions() {
    assert!(is_caret_compatible("1.2", "1.5.0"));
    assert!(!is_caret_compatible("1.2", "2.0.0"));
    assert!(is_caret_compatible("0.2.3", "0.2.5"));
    assert!(!is_caret_compatible("0.2.3", "0.3.0"));
}

#[test]
fn msrv_report_compares_toolchains() {
    assert_eq!(msrv_report(1_88, 1_85), "сборка разрешена");
    assert_eq!(msrv_report(1_80, 1_85), "cargo откажет: обновите тулчейн");
}

#[test]
fn deprecation_note_builds_message() {
    assert_eq!(
        deprecation_note("1.4.0", "parse_v2"),
        "устарело с 1.4.0: используйте parse_v2"
    );
}

#[test]
fn semver_violations_finds_removed_and_changed() {
    let old = ["fn parse(str) -> Result", "fn validate(str) -> bool"];
    let new = [
        "fn parse(str) -> Result",
        "fn validate(&str) -> bool",
        "fn load() -> Self",
    ];
    assert_eq!(
        semver_violations(&old, &new),
        vec![String::from("validate")]
    );
    let same = ["fn parse(str) -> Result"];
    assert!(semver_violations(&same, &same).is_empty());
}
