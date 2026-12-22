//! Задачи урока 25.7. «Экспорт и отчёты».
//!
//! Проверка из папки `practice`: `cargo test lesson_07`.
//!
//! Адреса и отчёты — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Крейт по задаче.
#[allow(unused_variables)]
pub fn excel_crate(task: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Адрес ячейки.
#[allow(unused_variables)]
pub fn cell_address(row: u32, column: u32) -> String {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Координаты графика.
#[allow(unused_variables)]
pub fn plot_axes(x_label: &str, y_label: &str) -> String {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Строка отчёта.
#[allow(unused_variables)]
pub fn report_line(name: &str, value: f64) -> String {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Сводный отчёт.
#[allow(unused_variables)]
pub fn summary_report(entries: &[(&str, f64)]) -> Vec<String> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_07_tests.rs"]
mod tests;
