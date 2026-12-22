//! Эталонные решения задач урока 21.1. «Что такое WebAssembly».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_01`.

/// Страница линейной памяти по спецификации — 64 КиБ.
pub const PAGE_BYTES: usize = 65_536;

/// Задача 1. Байты страниц.
pub fn page_bytes(pages: u32) -> usize {
    pages as usize * PAGE_BYTES
}

/// Задача 2. Помещается ли в память.
pub fn fits_in_memory(needed_bytes: usize, current_pages: u32) -> bool {
    needed_bytes <= page_bytes(current_pages)
}

/// Задача 3. Сколько страниц нужно.
pub fn pages_for(needed_bytes: usize) -> u32 {
    needed_bytes.div_ceil(PAGE_BYTES) as u32
}

/// Задача 4. Хост исполнения.
pub fn runtime_kind(host: &str) -> &'static str {
    match host {
        "browser" => "песочница вкладки",
        "node" => "Node.js: модуль как аддон",
        "wasmtime" => "серверный рантайм",
        _ => "неизвестный хост",
    }
}

/// Задача 5 со звёздочкой. Журнал роста памяти.
pub fn memory_growth_log(start_pages: u32, additions: &[usize]) -> Vec<u32> {
    let mut total = 0usize;
    let mut current = start_pages;
    let mut log = Vec::new();
    for addition in additions {
        total += addition;
        let needed = pages_for(total);
        if needed > current {
            current = needed;
        }
        log.push(current);
    }
    log
}

#[cfg(test)]
#[path = "../lesson_01_tests.rs"]
mod tests;
