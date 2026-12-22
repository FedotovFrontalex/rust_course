//! Тесты к задачам урока 23.8. «Диагностика».

use super::*;

#[test]
fn diag_tool_matches_questions() {
    assert_eq!(diag_tool("syscalls"), "strace: системные вызовы снаружи");
    assert_eq!(diag_tool("profile"), "perf: профиль процессора");
    assert_eq!(diag_tool("leaks"), "valgrind: утечки и гонки");
    assert_eq!(diag_tool("journal"), "журнал: первое место расследования");
    assert_eq!(diag_tool("hype"), "инструмент не подобран");
}

#[test]
fn leak_suspected_checks_difference() {
    assert!(leak_suspected(21001, 12001, 10));
    assert!(!leak_suspected(50, 50, 10));
    assert!(!leak_suspected(60, 50, 10));
}

#[test]
fn descriptor_safe_names_modes() {
    assert_eq!(descriptor_safe("raii"), "Drop закрывает: утечка невозможна");
    assert_eq!(descriptor_safe("manual"), "закрываю руками: жду ошибку");
    assert_eq!(
        descriptor_safe("raw"),
        "сырой без обёртки: утечка почти гарантирована"
    );
    assert_eq!(descriptor_safe("magic"), "режим не описан");
}

#[test]
fn diag_order_starts_with_journal() {
    assert_eq!(diag_order("journal"), "первое место: уровни и поля");
    assert_eq!(diag_order("repro"), "минимальный тест с тем же входом");
    assert_eq!(diag_order("profiler"), "только после воспроизведения");
    assert_eq!(diag_order("vibes"), "шаг не описан");
}

#[test]
fn descriptor_headroom_guards_zero() {
    assert_eq!(descriptor_headroom(1024, 24, 10), 100);
    assert_eq!(descriptor_headroom(1024, 1024, 10), 0);
    assert_eq!(descriptor_headroom(1024, 24, 0), 0);
}
