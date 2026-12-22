//! Тесты к задачам урока 18.5. «Настройка сборки».

use super::*;

#[test]
fn opt_level_describes_levels() {
    assert_eq!(opt_level_description(0), "без оптимизаций");
    assert_eq!(opt_level_description(1), "базовая оптимизация");
    assert_eq!(opt_level_description(2), "стандартная оптимизация");
    assert_eq!(opt_level_description(3), "максимальная оптимизация");
    assert_eq!(opt_level_description(7), "неизвестный уровень");
}

#[test]
fn profile_recommendation_matches_case() {
    assert_eq!(profile_recommendation(true, false), "lto = off");
    assert_eq!(profile_recommendation(false, true), "opt-level = s");
    assert_eq!(profile_recommendation(false, false), "lto = fat");
    assert_eq!(profile_recommendation(true, true), "lto = off");
}

#[test]
fn profile_for_names_environment() {
    assert!(profile_for("продакшен").contains("lto = fat"));
    assert!(profile_for("продакшен").contains("codegen-units = 1"));
    assert_eq!(profile_for("разработка"), "opt-level = 0, lto = off");
    assert_eq!(profile_for("тестирование"), "opt-level = 1");
    assert_eq!(profile_for("кухня"), "неизвестная среда");
}

#[test]
fn panic_strategy_matches_need() {
    assert_eq!(panic_strategy(true), "panic = \"unwind\"");
    assert_eq!(panic_strategy(false), "panic = \"abort\"");
}

#[test]
fn binary_size_counts_stripped_parts() {
    assert_eq!(binary_size_comparison(false, false), 3500);
    assert_eq!(binary_size_comparison(true, false), 3000);
    assert_eq!(binary_size_comparison(true, true), 1000);
}
