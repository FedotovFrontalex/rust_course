//! Практические задачи экзамена Модуля 23.
//!
//! Проверка из папки `practice`: `cargo test exam`.
//!
//! Вызовы, права и конвейеры — без сети и зависимостей.
//! Эталонные решения: `cargo test --features solutions exam`.

/// Задача 1. Бюджет вызовов.
#[allow(unused_variables)]
pub fn write_call_count(total_bytes: usize, buffer_size: usize) -> usize {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Права файла.
#[allow(unused_variables)]
pub fn mode_describes(mode: u32) -> &'static str {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Разбор конвейера.
#[allow(unused_variables)]
pub fn split_stages(line: &str) -> usize {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Тайм-аут чтения.
#[allow(unused_variables)]
pub fn read_timeout_ok(timeout_ms: u32, wait_ms: u32) -> bool {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
