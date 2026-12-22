//! Тесты этапных задач диплома.

use super::*;

// --- Урок 26.1. Проектирование ---

#[test]
fn design_stage_has_four_steps() {
    assert_eq!(design_stage().len(), 4);
}

#[test]
fn topic_fits_accepts() {
    assert_eq!(topic_fits(8, true, true), "подходит");
}

#[test]
fn topic_fits_rejects_volume() {
    assert_eq!(topic_fits(40, true, true), "пересмотрите объём");
    assert_eq!(topic_fits(2, true, true), "пересмотрите объём");
}

#[test]
fn topic_fits_requires_demo() {
    assert_eq!(topic_fits(8, false, true), "нужна демонстрация");
}

#[test]
fn topic_fits_requires_course() {
    assert_eq!(topic_fits(8, true, false), "подключите модули курса");
}

#[test]
fn requirement_line_formats() {
    assert_eq!(
        requirement_line("CSV-файл", "Parquet", "≤ 4 ГБ RAM"),
        "вход: CSV-файл; выход: Parquet; ограничение: ≤ 4 ГБ RAM"
    );
}

#[test]
fn adr_title_pads_number() {
    assert_eq!(
        adr_title(1, "крейты домена и адаптера"),
        "ADR-0001: крейты домена и адаптера"
    );
}

#[test]
fn stage_estimate_doubles() {
    assert_eq!(stage_estimate(5), 10);
    assert_eq!(stage_estimate(0), 0);
}

// --- Урок 26.2. Разработка ---

#[test]
fn development_stage_has_four_steps() {
    assert_eq!(development_stage().len(), 4);
}

#[test]
fn stage_order_maps() {
    assert_eq!(stage_order(1), "логика: домен с тестами");
    assert_eq!(stage_order(2), "интеграция: адаптеры к ОС");
    assert_eq!(stage_order(3), "интерфейс: CLI/GUI");
    assert_eq!(stage_order(9), "этап не описан");
}

#[test]
fn stage_complete_needs_all() {
    assert!(stage_complete(true, true, true));
    assert!(!stage_complete(true, false, true));
    assert!(!stage_complete(false, false, false));
}

#[test]
fn review_points_clean() {
    assert!(review_points(false, false, true).is_empty());
}

#[test]
fn review_points_flags() {
    assert_eq!(
        review_points(true, false, false),
        vec![
            "архитектура дрейфует".to_string(),
            "этап отстаёт".to_string()
        ]
    );
}

#[test]
fn plan_delta_on_plan() {
    assert_eq!(plan_delta(10, 10), "по плану");
}

#[test]
fn plan_delta_behind() {
    assert_eq!(plan_delta(10, 7), "отставание 30%");
    assert_eq!(plan_delta(4, 1), "отставание 75%");
}

// --- Урок 26.3. Выпуск ---

#[test]
fn release_stage_has_four_steps() {
    assert_eq!(release_stage().len(), 4);
}

#[test]
fn release_gate_green() {
    assert_eq!(
        release_gate(true, true, true, true),
        vec!["гейт пройден".to_string()]
    );
}

#[test]
fn release_gate_one_red() {
    assert_eq!(
        release_gate(true, false, true, true),
        vec!["clippy".to_string()]
    );
}

#[test]
fn release_gate_lists_all() {
    assert_eq!(
        release_gate(false, false, false, false),
        vec![
            "тесты".to_string(),
            "clippy".to_string(),
            "документация".to_string(),
            "метаданные".to_string(),
        ]
    );
}

#[test]
fn readme_ok_needs_all() {
    assert!(readme_ok(true, true, true));
    assert!(!readme_ok(true, false, true));
}

#[test]
fn release_artifact_maps() {
    assert_eq!(release_artifact("library"), "crates.io");
    assert_eq!(release_artifact("cli"), "инсталляторы матрицей");
    assert_eq!(release_artifact("service"), "контейнер");
    assert_eq!(release_artifact("plugin"), "тип не описан");
}

#[test]
fn version_tag_formats() {
    assert_eq!(version_tag("v", "1.0.0"), "v1.0.0");
    assert_eq!(version_tag("", "1.0.0"), "1.0.0");
}

// --- Урок 26.4. Защита ---

#[test]
fn defense_stage_has_four_steps() {
    assert_eq!(defense_stage().len(), 4);
}

#[test]
fn defense_answer_cites_support() {
    assert_eq!(
        defense_answer("почему Parquet", "ADR-0002 и замер 2.3x"),
        "почему Parquet: см. ADR-0002 и замер 2.3x"
    );
}

#[test]
fn weakness_honest_maps() {
    assert_eq!(weakness_honest(true, true), "честно: описано в ADR");
    assert_eq!(weakness_honest(true, false), "скрыто: хуже для защиты");
    assert_eq!(weakness_honest(false, false), "не найдено: проверьте ещё");
}

#[test]
fn growth_plan_maps() {
    assert_eq!(growth_plan(1), "новые платформы");
    assert_eq!(growth_plan(2), "оптимизации по профилю");
    assert_eq!(growth_plan(3), "v2 с новыми фичами");
    assert_eq!(growth_plan(9), "шаг не описан");
}

#[test]
fn demo_ready_all_green() {
    assert_eq!(
        demo_ready(true, true, true),
        vec!["демонстрация готова".to_string()]
    );
}

#[test]
fn demo_ready_lists_problems() {
    assert_eq!(
        demo_ready(false, true, true),
        vec!["сценарий не отрепетирован".to_string()]
    );
    assert_eq!(
        demo_ready(false, false, false),
        vec![
            "сценарий не отрепетирован".to_string(),
            "данные не подготовлены".to_string(),
            "вне 5–10 минут".to_string(),
        ]
    );
}
