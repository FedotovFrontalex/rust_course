//! Отчёты.

use super::stats;

/// Задача 3.
pub fn line(name: &str, values: &[i32]) -> String {
    match stats::average(values) {
        Some(average) => {
            let total = stats::total(values);
            format!("Отчёт «{name}»: сумма {total}, среднее {average}")
        }
        None => format!("Отчёт «{name}»: данных нет"),
    }
}
