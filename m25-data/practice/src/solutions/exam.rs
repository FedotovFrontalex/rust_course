//! Эталонные решения практических задач экзамена Модуля 25.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.

/// Задача 1. Модель хранения.
pub fn storage_model(kind: &str) -> &'static str {
    match kind {
        "row" => "строчная: записи подряд",
        "columnar" => "колоночная: значения поля подряд",
        _ => "модель не описана",
    }
}

/// Задача 2. Пакеты.
pub fn batches_needed(total_rows: usize, batch_rows: usize) -> usize {
    if batch_rows == 0 {
        return 0;
    }
    total_rows.div_ceil(batch_rows)
}

/// Задача 3. Средний по группам.
pub fn mean_by_group(values: &[(String, u32)]) -> Vec<(String, f64)> {
    use std::collections::BTreeMap;
    let mut sums: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    for (group, value) in values {
        let entry = sums.entry(group.clone()).or_insert((0, 0));
        entry.0 += *value as u64;
        entry.1 += 1;
    }
    sums.into_iter()
        .map(|(group, (sum, count))| (group, sum as f64 / count as f64))
        .collect()
}

/// Задача 4. Строка отчёта.
pub fn report_line(name: &str, value: f64) -> String {
    format!("{name}\t{value:.2}")
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
