//! Тесты отчёта.

use etl_tool::report_line;

#[test]
fn report_line_formats_row() {
    assert_eq!(report_line("Анна", 25), "Анна\t25");
}

#[test]
fn report_line_uses_tabs() {
    let line = report_line("Борис", 31);
    assert!(line.contains('\t'));
}
