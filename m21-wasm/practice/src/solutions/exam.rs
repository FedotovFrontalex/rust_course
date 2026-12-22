//! Эталонные решения практических задач экзамена Модуля 21.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.

/// Страница линейной памяти по спецификации — 64 КиБ.
pub const PAGE_BYTES: usize = 65_536;

/// Задача 1. Байты страниц.
pub fn page_bytes(pages: u32) -> usize {
    pages as usize * PAGE_BYTES
}

/// Задача 1. Страницы с округлением вверх.
pub fn pages_for(needed_bytes: usize) -> u32 {
    needed_bytes.div_ceil(PAGE_BYTES) as u32
}

/// Задача 2. Импорт клея.
pub fn esm_import(module: &str, exports: &[&str]) -> String {
    if exports.is_empty() {
        return format!("import init from './{module}.js';");
    }
    let list = exports.join(", ");
    format!("import init, {{ {list} }} from './{module}.js';")
}

/// Задача 3. Option через границу.
pub fn js_of_option(value: Option<u32>) -> String {
    match value {
        Some(number) => number.to_string(),
        None => String::from("undefined"),
    }
}

/// Задача 4. Цена границы.
pub fn copy_cost(calls: u32, per_call_bytes: usize) -> usize {
    calls as usize * per_call_bytes
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
