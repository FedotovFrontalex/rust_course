//! Эталонные решения задач урока 25.2. «Polars».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_02`.

/// Задача 1. Жадный против ленивого.
pub fn frame_mode(kind: &str) -> &'static str {
    match kind {
        "eager" => "DataFrame: каждый шаг сразу",
        "lazy" => "LazyFrame: план + collect + оптимизатор",
        _ => "режим не описан",
    }
}

/// Задача 2. Описание выражения.
pub fn expr_description(op: &str, column: &str) -> String {
    match op {
        "filter" => format!("filter({column} > порог)"),
        "group" => format!("group({column})"),
        "mean" => format!("mean({column})"),
        _ => String::from("операция не описана"),
    }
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

/// Задача 4. Оптимизация проекции.
pub fn projected_columns(all: &[&str], used: &[&str]) -> usize {
    all.iter()
        .filter(|column| used.contains(column))
        .count()
}

/// Задача 5 со звёздочкой. Цепочка операций.
pub fn plan_cost(steps: &[(&str, usize)]) -> usize {
    let mut total = 0;
    let mut previous_was_scan = false;
    for (step, cost) in steps {
        if *step == "filter" && previous_was_scan {
            // проталкивание фильтра: фильтр приписан к скану
        } else {
            total += cost;
        }
        previous_was_scan = *step == "scan";
    }
    total
}

#[cfg(test)]
#[path = "../lesson_02_tests.rs"]
mod tests;
