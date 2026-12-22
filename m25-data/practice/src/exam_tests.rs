//! Тесты к практическим задачам экзамена Модуля 25.

use super::*;

#[test]
fn storage_model_names_paradigms() {
    assert_eq!(storage_model("row"), "строчная: записи подряд");
    assert_eq!(
        storage_model("columnar"),
        "колоночная: значения поля подряд"
    );
    assert_eq!(storage_model("html"), "модель не описана");
}

#[test]
fn batches_needed_rounds_up() {
    assert_eq!(batches_needed(10000, 8192), 2);
    assert_eq!(batches_needed(0, 8192), 0);
    assert_eq!(batches_needed(100, 0), 0);
}

#[test]
fn mean_by_group_averages_sorted() {
    let values = [
        (String::from("а"), 10),
        (String::from("б"), 20),
        (String::from("а"), 30),
    ];
    assert_eq!(
        mean_by_group(&values),
        vec![(String::from("а"), 20.0), (String::from("б"), 20.0)]
    );
}

#[test]
fn report_line_formats_value() {
    assert_eq!(report_line("Москва", 41250.5), "Москва\t41250.50");
}
