//! Пользовательский взгляд на библиотеку: только то, что доступно снаружи.

use task_core::{ChecklistReport, Manager, PlainReport, Priority, Report};

#[test]
fn reports_are_available_from_the_crate_root() {
    let mut manager = Manager::new();
    manager
        .add("Подготовить отчёт", Priority::High, &["работа"])
        .expect("задача добавляется");
    manager
        .add("Купить продукты", Priority::Low, &["дом"])
        .expect("задача добавляется");
    let reports: Vec<Box<dyn Report>> = vec![Box::new(PlainReport), Box::new(ChecklistReport)];
    let plain = reports[0].render(&manager);
    assert!(plain.starts_with("== Все задачи =="));
    assert!(plain.contains("#2 «Купить продукты» — низкий"));
    let checklist = reports[1].render(&manager);
    assert!(checklist.contains("[ ] #1 Подготовить отчёт"));
}

#[test]
fn errors_are_available_from_the_crate_root() {
    let mut manager = Manager::new();
    let broken = manager.add("а;б", Priority::Medium, &[]);
    assert!(broken.is_err());
    assert!(manager.is_empty());
}
