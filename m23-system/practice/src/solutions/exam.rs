//! Эталонные решения практических задач экзамена Модуля 23.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.

/// Задача 1. Бюджет вызовов.
pub fn write_call_count(total_bytes: usize, buffer_size: usize) -> usize {
    if buffer_size == 0 {
        return 0;
    }
    total_bytes.div_ceil(buffer_size)
}

/// Задача 2. Права файла.
pub fn mode_describes(mode: u32) -> &'static str {
    match mode {
        0o600 => "только владелец",
        0o644 => "владелец пишет, все читают",
        _ => "нестандартный режим",
    }
}

/// Задача 3. Разбор конвейера.
pub fn split_stages(line: &str) -> usize {
    line.split('|')
        .filter(|stage| !stage.trim().is_empty())
        .count()
}

/// Задача 4. Тайм-аут чтения.
pub fn read_timeout_ok(timeout_ms: u32, wait_ms: u32) -> bool {
    wait_ms <= timeout_ms
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
