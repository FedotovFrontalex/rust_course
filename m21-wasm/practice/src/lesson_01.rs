//! Задачи урока 21.1. «Что такое WebAssembly».
//!
//! Проверка из папки `practice`: `cargo test lesson_01`.
//!
//! Страницы памяти и хосты — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Страница линейной памяти по спецификации — 64 КиБ.
pub const PAGE_BYTES: usize = 65_536;

/// Задача 1. Байты страниц.
#[allow(unused_variables)]
pub fn page_bytes(pages: u32) -> usize {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Помещается ли в память.
#[allow(unused_variables)]
pub fn fits_in_memory(needed_bytes: usize, current_pages: u32) -> bool {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Сколько страниц нужно.
#[allow(unused_variables)]
pub fn pages_for(needed_bytes: usize) -> u32 {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Хост исполнения.
#[allow(unused_variables)]
pub fn runtime_kind(host: &str) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Журнал роста памяти.
#[allow(unused_variables)]
pub fn memory_growth_log(start_pages: u32, additions: &[usize]) -> Vec<u32> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_01_tests.rs"]
mod tests;
