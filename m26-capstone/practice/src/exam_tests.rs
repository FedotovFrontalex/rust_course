//! Тесты практических задач экзамена Модуля 26.

use super::*;

#[test]
fn capstone_plan_has_four_stages() {
    let plan = capstone_plan();
    assert_eq!(plan.len(), 4);
    assert_eq!(plan[0], "проектирование: тема, требования, ADR");
    assert_eq!(plan[3], "защита: демо, архитектура, вопросы");
}

#[test]
fn capstone_gate_green() {
    assert_eq!(
        capstone_gate(true, true, true, true),
        vec!["диплом готов".to_string()]
    );
}

#[test]
fn capstone_gate_one_red() {
    assert_eq!(
        capstone_gate(true, true, false, true),
        vec!["ADR".to_string()]
    );
}

#[test]
fn capstone_gate_lists_all() {
    assert_eq!(
        capstone_gate(false, false, false, false),
        vec![
            "тесты".to_string(),
            "документация".to_string(),
            "ADR".to_string(),
            "демонстрация".to_string(),
        ]
    );
}

#[test]
fn defense_report_cites_adr() {
    assert_eq!(
        defense_report("почему Parquet", 2),
        "почему Parquet: см. ADR-0002"
    );
}

#[test]
fn capstone_score_full() {
    assert_eq!(capstone_score(true, true, true, true), "диплом сдан");
}

#[test]
fn capstone_score_three() {
    assert_eq!(capstone_score(true, true, true, false), "почти готов");
}

#[test]
fn capstone_score_early() {
    assert_eq!(
        capstone_score(true, false, false, false),
        "продолжайте работу"
    );
}
