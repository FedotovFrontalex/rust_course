//! Задачи урока 21.2. «Инструменты и первая сборка».
//!
//! Проверка из папки `practice`: `cargo test lesson_02`.
//!
//! Каталог pkg и рост памяти — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Страница линейной памяти по спецификации — 64 КиБ (урок 21.1).
pub const PAGE_BYTES: usize = 65_536;

/// Страницы с округлением вверх — дано из урока 21.1.
pub fn pages_for(needed_bytes: usize) -> u32 {
    needed_bytes.div_ceil(PAGE_BYTES) as u32
}

/// Задача 1. Файлы каталога pkg.
#[allow(unused_variables)]
pub fn pkg_files(crate_name: &str) -> Vec<String> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Импорт клея.
#[allow(unused_variables)]
pub fn esm_import(module: &str, exports: &[&str]) -> String {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Команда сборки.
#[allow(unused_variables)]
pub fn build_command(target: &str) -> &'static str {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Рост памяти модуля.
#[allow(unused_variables)]
pub fn grow_memory(needed_bytes: usize, current_pages: u32) -> u32 {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Оценка размера после gzip.
#[allow(unused_variables)]
pub fn gz_size(wasm_kb: u32, js_kb: u32, ratio: f64) -> u32 {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_02_tests.rs"]
mod tests;
