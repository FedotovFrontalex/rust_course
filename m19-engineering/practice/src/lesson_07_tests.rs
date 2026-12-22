//! Тесты к задачам урока 19.7. «Отладка и ревью».

use super::*;

#[test]
fn backtrace_level_maps_env_values() {
    assert_eq!(backtrace_level("1"), "краткая трассировка");
    assert_eq!(backtrace_level("0"), "без трассировки");
    assert_eq!(backtrace_level(""), "без трассировки");
    assert_eq!(backtrace_level("full"), "полная трассировка");
    assert_eq!(backtrace_level("2"), "неизвестное значение");
}

#[test]
fn debug_tool_names_instruments() {
    assert_eq!(
        debug_tool("gdb"),
        "rust-gdb: обёртка gdb с точками останова"
    );
    assert_eq!(debug_tool("magic"), "неизвестный инструмент");
}

#[test]
fn review_question_asks_the_checklist() {
    assert_eq!(
        review_question("безопасность"),
        "внешние данные проверены перед использованием?"
    );
    assert_eq!(review_question("стиль"), "пункт не из чек-листа");
}

#[test]
fn pr_size_bands_by_lines() {
    assert_eq!(pr_size(100), "компактный PR");
    assert_eq!(pr_size(400), "нормальный");
    assert_eq!(pr_size(900), "большой: дробить");
    assert_eq!(pr_size(1500), "огромный: обязательно дробить");
}

#[test]
fn backtrace_files_deduplicates_in_order() {
    let lines = [
        "at src/main.rs:7:2",
        "at core/src/libcore.rs:1:1",
        "at src/main.rs:7:2",
    ];
    assert_eq!(
        backtrace_files(&lines),
        vec![
            String::from("src/main.rs"),
            String::from("core/src/libcore.rs")
        ]
    );
    let noise = ["note: Some details are omitted"];
    assert!(backtrace_files(&noise).is_empty());
}
