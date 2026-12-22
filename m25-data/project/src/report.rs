//! Отчёт: строка загрузки с форматированием (уроки 25.7 и 25.2).

/// Строка отчёта: имя и возраст с табуляцией.
pub fn report_line(name: &str, age: u32) -> String {
    format!("{name}\t{age}")
}

#[cfg(test)]
#[path = "../tests/report_tests.rs"]
mod tests;
