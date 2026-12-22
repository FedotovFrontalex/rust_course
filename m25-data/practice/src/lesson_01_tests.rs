//! Тесты к задачам урока 25.1. «Колоночная модель Arrow».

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
fn batch_pages_rounds_up() {
    assert_eq!(batch_pages(10000, 8192), 2);
    assert_eq!(batch_pages(0, 8192), 0);
    assert_eq!(batch_pages(100, 0), 0);
}

#[test]
fn schema_fields_joins_pairs() {
    let fields = [("имя", "Utf8"), ("возраст", "Int64")];
    assert_eq!(schema_fields(&fields), "имя: Utf8, возраст: Int64");
    assert_eq!(schema_fields(&[]), "");
}

#[test]
fn slice_bounds_checks_limits() {
    assert_eq!(slice_bounds(5, 1, 3), Ok(4));
    assert_eq!(slice_bounds(5, 0, 0), Ok(0));
    assert_eq!(slice_bounds(5, 3, 3), Err("срез выходит за границы"));
}

#[test]
fn buffer_bytes_multiplies_by_eight() {
    let values = [10, 20, 30];
    assert_eq!(buffer_bytes(&values), 24);
    assert_eq!(buffer_bytes(&[]), 0);
}
