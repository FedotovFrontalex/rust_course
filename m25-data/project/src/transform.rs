//! Преобразование: фильтр и сортировка строк (уроки 25.2 и 18.4).

use crate::extract::CsvRow;

/// Фильтр: взрослые (возраст ≥ порога).
pub fn filter_rows(rows: &[CsvRow], min_age: u32) -> Vec<CsvRow> {
    rows.iter()
        .filter(|row| row.age >= min_age)
        .cloned()
        .collect()
}

/// Сортировка по возрастанию возраста.
pub fn sort_rows(rows: &mut Vec<CsvRow>) {
    rows.sort_by_key(|row| row.age);
}

#[cfg(test)]
#[path = "../tests/transform_tests.rs"]
mod tests;
