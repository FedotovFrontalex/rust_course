//! Тесты преобразования.

use etl_tool::{filter_rows, sort_rows, CsvRow};

fn row(name: &str, age: u32) -> CsvRow {
    CsvRow {
        name: String::from(name),
        age,
    }
}

#[test]
fn filter_keeps_adults() {
    let rows = [row("дети", 10), row("взрослый", 25)];
    assert_eq!(filter_rows(&rows, 18), vec![row("взрослый", 25)]);
    assert!(filter_rows(&rows, 100).is_empty());
}

#[test]
fn sort_orders_by_age() {
    let mut rows = vec![row("старший", 40), row("младший", 18)];
    sort_rows(&mut rows);
    assert_eq!(rows[0].name, "младший");
    assert_eq!(rows[1].name, "старший");
}
