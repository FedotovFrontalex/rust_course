//! Тесты к задачам урока 19.3. «Безопасность зависимостей».

use super::*;

#[test]
fn severity_levels_band_by_score() {
    assert_eq!(severity_level(1), "низкая");
    assert_eq!(severity_level(5), "средняя");
    assert_eq!(severity_level(9), "критическая");
    assert_eq!(severity_level(11), "неизвестный балл");
}

#[test]
fn audit_verdict_puts_vulnerabilities_first() {
    assert_eq!(audit_verdict(1, 0), "исправьте уязвимости перед релизом");
    assert_eq!(
        audit_verdict(0, 2),
        "предупреждения RUSTSEC посмотрите перед релизом"
    );
    assert_eq!(audit_verdict(0, 0), "чисто");
}

#[test]
fn license_allowlist_gates_licenses() {
    assert!(license_allowed("Apache-2.0"));
    assert!(license_allowed("MIT"));
    assert!(!license_allowed("GPL-3.0-only"));
}

#[test]
fn deny_sections_describe_checks() {
    assert_eq!(
        deny_section("bans"),
        "запрещённые крейты и дубликаты версий"
    );
    assert_eq!(deny_section("style"), "неизвестная проверка");
}

#[test]
fn duplicate_versions_finds_multiple_versions() {
    let deps = ["serde 1.0.228", "time 0.3.36", "serde 0.9.5"];
    assert_eq!(duplicate_versions(&deps), vec![String::from("serde")]);
    let same = ["serde 1.0.228", "serde 1.0.228"];
    assert!(duplicate_versions(&same).is_empty());
}
