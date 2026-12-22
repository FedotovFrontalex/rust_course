//! Тесты к задачам урока 20.6. «Ошибки приложения».

use super::*;

#[test]
fn error_display_matches_attribute_texts() {
    assert_eq!(
        error_display(&AppError::NotFound { id: 5 }),
        "заметка 5 не найдена"
    );
    assert_eq!(error_display(&AppError::EmptyText), "текст пуст");
    assert_eq!(error_display(&AppError::Timeout), "истёк срок");
}

#[test]
fn classify_maps_statuses() {
    assert_eq!(classify(404), AppError::NotFound { id: 404 });
    assert_eq!(classify(400), AppError::EmptyText);
    assert_eq!(classify(503), AppError::Timeout);
}

#[test]
fn context_line_joins_layers() {
    assert_eq!(
        context_line("не удалось открыть файл", "нет такого пути"),
        "не удалось открыть файл: нет такого пути"
    );
}

#[test]
fn bail_check_exits_early() {
    assert_eq!(bail_check(""), Err(String::from("текст пуст")));
    assert_eq!(bail_check("  текст "), Ok("текст"));
}

#[test]
fn chain_report_joins_reasons() {
    let parts = vec![
        String::from("сборка"),
        String::from("загрузка"),
        String::from("файл"),
    ];
    assert_eq!(chain_report(&parts), "сборка: загрузка: файл");
    let single = vec![String::from("корень")];
    assert_eq!(chain_report(&single), "корень");
    assert_eq!(chain_report(&[]), "");
}
