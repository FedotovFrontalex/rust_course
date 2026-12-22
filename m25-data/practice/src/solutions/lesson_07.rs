//! Эталонные решения задач урока 25.7. «Экспорт и отчёты».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_07`.

/// Задача 1. Крейт по задаче.
pub fn excel_crate(task: &str) -> &'static str {
    match task {
        "read" => "calamine: чтение XLSX",
        "write" => "rust_xlsxwriter: запись XLSX",
        "chart" => "plotters: графики",
        _ => "крейт не описан",
    }
}

/// Задача 2. Адрес ячейки.
pub fn cell_address(row: u32, column: u32) -> String {
    let letter = std::char::from_u32(b'A' as u32 + column).expect("колонка");
    format!("{letter}{}", row + 1)
}

/// Задача 3. Координаты графика.
pub fn plot_axes(x_label: &str, y_label: &str) -> String {
    format!("X: {x_label}, Y: {y_label}")
}

/// Задача 4. Строка отчёта.
pub fn report_line(name: &str, value: f64) -> String {
    format!("{name}\t{value:.2}")
}

/// Задача 5 со звёздочкой. Сводный отчёт.
pub fn summary_report(entries: &[(&str, f64)]) -> Vec<String> {
    let mut report = vec![String::from("Сводка")];
    for (name, value) in entries {
        report.push(report_line(name, *value));
    }
    report
}

#[cfg(test)]
#[path = "../lesson_07_tests.rs"]
mod tests;
