//! Эталонные решения задач урока 21.2. «Инструменты и первая сборка».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_02`.

/// Страница линейной памяти по спецификации — 64 КиБ (урок 21.1).
pub const PAGE_BYTES: usize = 65_536;

/// Страницы с округлением вверх — дано из урока 21.1.
pub fn pages_for(needed_bytes: usize) -> u32 {
    needed_bytes.div_ceil(PAGE_BYTES) as u32
}

/// Задача 1. Файлы каталога pkg.
pub fn pkg_files(crate_name: &str) -> Vec<String> {
    vec![
        format!("{crate_name}_bg.wasm"),
        format!("{crate_name}.js"),
        format!("{crate_name}_bg.wasm.d.ts"),
        String::from("package.json"),
    ]
}

/// Задача 2. Импорт клея.
pub fn esm_import(module: &str, exports: &[&str]) -> String {
    if exports.is_empty() {
        return format!("import init from './{module}.js';");
    }
    let list = exports.join(", ");
    format!("import init, {{ {list} }} from './{module}.js';")
}

/// Задача 3. Команда сборки.
pub fn build_command(target: &str) -> &'static str {
    match target {
        "web" => "wasm-pack build --target web",
        "bundler" => "wasm-pack build --target bundler",
        "nodejs" => "wasm-pack build --target nodejs",
        _ => "неизвестная цель",
    }
}

/// Задача 4. Рост памяти модуля.
pub fn grow_memory(needed_bytes: usize, current_pages: u32) -> u32 {
    current_pages.max(pages_for(needed_bytes))
}

/// Задача 5 со звёздочкой. Оценка размера после gzip.
pub fn gz_size(wasm_kb: u32, js_kb: u32, ratio: f64) -> u32 {
    ((wasm_kb + js_kb) as f64 * ratio).round() as u32
}

#[cfg(test)]
#[path = "../lesson_02_tests.rs"]
mod tests;
