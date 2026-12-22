//! Эталонные решения задач урока 25.1. «Колоночная модель Arrow».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_01`.

/// Задача 1. Модель хранения.
pub fn storage_model(kind: &str) -> &'static str {
    match kind {
        "row" => "строчная: записи подряд",
        "columnar" => "колоночная: значения поля подряд",
        _ => "модель не описана",
    }
}

/// Задача 2. Число страниц пакета.
pub fn batch_pages(rows: usize, batch_size: usize) -> usize {
    if batch_size == 0 {
        return 0;
    }
    rows.div_ceil(batch_size)
}

/// Задача 3. Схема полей.
pub fn schema_fields(fields: &[(&str, &str)]) -> String {
    fields
        .iter()
        .map(|(name, field_type)| format!("{name}: {field_type}"))
        .collect::<Vec<String>>()
        .join(", ")
}

/// Задача 4. Срез массива.
pub fn slice_bounds(len: usize, offset: usize, slice_len: usize) -> Result<usize, &'static str> {
    let end = offset + slice_len;
    if end > len {
        return Err("срез выходит за границы");
    }
    Ok(end)
}

/// Задача 5 со звёздочкой. Размер буфера.
pub fn buffer_bytes(values: &[i64]) -> usize {
    values.len() * std::mem::size_of::<i64>()
}

#[cfg(test)]
#[path = "../lesson_01_tests.rs"]
mod tests;
