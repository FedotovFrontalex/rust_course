//! Эталонные решения задач урока 25.4. «Больше оперативной памяти».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_04`.

/// Задача 1. Память: поток или весь файл.
pub fn memory_model(mode: &str) -> &'static str {
    match mode {
        "all" => "O(файл): всё в RAM",
        "stream" => "O(пакет): по частям",
        _ => "режим не описан",
    }
}

/// Задача 2. Пакетов в файле.
pub fn batches_needed(total_rows: usize, batch_rows: usize) -> usize {
    if batch_rows == 0 {
        return 0;
    }
    total_rows.div_ceil(batch_rows)
}

/// Задача 3. Память колонки.
pub fn column_memory(rows: usize, bytes_per_value: usize) -> usize {
    rows * bytes_per_value
}

/// Задача 4. Бюджет вмещает ли пакет.
pub fn batch_fits(bytes_needed: usize, ram_budget: usize) -> &'static str {
    if bytes_needed > ram_budget {
        "не влезает: уменьшите пакет"
    } else {
        "влезает"
    }
}

/// Задача 5 со звёздочкой. Поток в бюджет.
pub fn max_batch_rows(bytes_per_row: usize, ram_budget: usize) -> usize {
    if bytes_per_row == 0 {
        return 0;
    }
    ram_budget / bytes_per_row
}

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;
