//! Тесты к задачам урока 25.7. «Экспорт и отчёты».

use super::*;

#[test]
fn excel_crate_matches_tasks() {
    assert_eq!(excel_crate("read"), "calamine: чтение XLSX");
    assert_eq!(excel_crate("write"), "rust_xlsxwriter: запись XLSX");
    assert_eq!(excel_crate("chart"), "plotters: графики");
    assert_eq!(excel_crate("pdf"), "крейт не описан");
}

#[test]
fn cell_address_uses_a1_style() {
    assert_eq!(cell_address(0, 0), "A1");
    assert_eq!(cell_address(4, 2), "C5");
}

#[test]
fn plot_axes_labels_both() {
    assert_eq!(
        plot_axes("месяц", "средний чек"),
        "X: месяц, Y: средний чек"
    );
}

#[test]
fn report_line_formats_value() {
    assert_eq!(report_line("Москва", 41250.5), "Москва\t41250.50");
}

#[test]
fn summary_report_starts_with_header() {
    let entries = [("Москва", 100.0), ("Самара", 200.0)];
    assert_eq!(
        summary_report(&entries),
        vec![
            String::from("Сводка"),
            String::from("Москва\t100.00"),
            String::from("Самара\t200.00"),
        ]
    );
    assert_eq!(summary_report(&[]), vec!["Сводка"]);
}
