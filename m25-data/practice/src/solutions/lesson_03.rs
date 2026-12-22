//! Эталонные решения задач урока 25.3. «Форматы данных».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_03`.

/// Задача 1. Формат по задаче.
pub fn format_for(task: &str) -> &'static str {
    match task {
        "analytics" => "Parquet",
        "api" => "JSON",
        "people" => "CSV",
        "ipc" => "Arrow IPC",
        _ => "формат не выбран",
    }
}

/// Задача 2. Модель формата.
pub fn format_model(format: &str) -> &'static str {
    match format {
        "parquet" | "arrow" => "колоночный",
        "csv" | "json" => "строчный",
        _ => "формат не описан",
    }
}

/// Задача 3. Признак Parquet.
pub fn is_analytical(compressed: bool, columnar: bool, schema_in_file: bool) -> bool {
    compressed && columnar && schema_in_file
}

/// Задача 4. Расширение файла.
pub fn format_by_extension(extension: &str) -> &'static str {
    match extension {
        ".csv" => "CSV",
        ".json" => "JSON",
        ".parquet" => "Parquet",
        ".arrow" => "Arrow IPC",
        _ => "неизвестное расширение",
    }
}

/// Задача 5 со звёздочкой. Выбор сжатия.
pub fn compression_for(use_case: &str) -> &'static str {
    match use_case {
        "archive" => "zstd: сильное сжатие",
        "queries" => "snappy: быстрая распаковка",
        "raw" => "без сжатия",
        _ => "кодек не выбран",
    }
}

#[cfg(test)]
#[path = "../lesson_03_tests.rs"]
mod tests;
