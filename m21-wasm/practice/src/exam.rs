//! Практические задачи экзамена Модуля 21.
//!
//! Проверка из папки `practice`: `cargo test exam`.
//!
//! Страницы, клей и граница — без сети и зависимостей.
//! Эталонные решения: `cargo test --features solutions exam`.

/// Страница линейной памяти по спецификации — 64 КиБ.
pub const PAGE_BYTES: usize = 65_536;

/// Задача 1. Байты страниц.
#[allow(unused_variables)]
pub fn page_bytes(pages: u32) -> usize {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 1. Страницы с округлением вверх.
#[allow(unused_variables)]
pub fn pages_for(needed_bytes: usize) -> u32 {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Импорт клея.
#[allow(unused_variables)]
pub fn esm_import(module: &str, exports: &[&str]) -> String {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Option через границу.
#[allow(unused_variables)]
pub fn js_of_option(value: Option<u32>) -> String {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Цена границы.
#[allow(unused_variables)]
pub fn copy_cost(calls: u32, per_call_bytes: usize) -> usize {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
