//! Тесты извлечения.

use etl_tool::{parse_csv, parse_csv_lines, CsvRow, ParseError};

#[test]
fn parse_csv_row() {
    let row = parse_csv("Анна,25").expect("строка");
    assert_eq!(row, CsvRow { name: String::from("Анна"), age: 25 });
}

#[test]
fn parse_csv_rejects_bad_rows() {
    assert_eq!(parse_csv("только имя"), Err(ParseError::BadFieldCount));
    assert_eq!(parse_csv("Анна,не возраст"), Err(ParseError::BadAge));
}

#[test]
fn parse_csv_lines_skips_header() {
    let text = "name,age\nАнна,25\nБорис,31\n";
    let rows = parse_csv_lines(text).expect("разбор");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1].name, "Борис");
}

#[test]
fn parse_csv_lines_rejects_bad_line() {
    assert_eq!(
        parse_csv_lines("name,age\nбез возраста"),
        Err(ParseError::BadFieldCount)
    );
}
