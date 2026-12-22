//! Тесты к задачам урока 20.7. «Решения и компромиссы».

use super::*;

#[test]
fn adr_name_builds_path() {
    assert_eq!(adr_name(7, "sqlite"), "docs/adr/0007-sqlite.md");
    assert_eq!(adr_name(123, "adr-note"), "docs/adr/0123-adr-note.md");
}

#[test]
fn reading_order_names_stages() {
    assert_eq!(reading_order("docs"), "документация и примеры");
    assert_eq!(reading_order("src"), "источники по ссылкам [src]");
    assert_eq!(reading_order("wiki"), "неизвестный этап");
}

#[test]
fn supersede_links_decisions() {
    assert_eq!(supersede(3, 12), "ADR-0003 отменён ADR-0012");
}

#[test]
fn pr_readiness_gates_the_review() {
    assert_eq!(pr_readiness("", true), "опишите, что и зачем");
    assert_eq!(pr_readiness("fix", false), "добавьте тесты");
    assert_eq!(pr_readiness("fix: parse_v2", true), "PR готов к ревью");
}

#[test]
fn decision_record_builds_header() {
    assert_eq!(
        decision_record(7, "Принято", "sqlite для хранения"),
        "# ADR-0007: sqlite для хранения\n\nСтатус: Принято\n"
    );
}
