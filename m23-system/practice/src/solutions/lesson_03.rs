//! Эталонные решения задач урока 23.3. «Отображение файлов в память».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_03`.

/// Задача 1. Страницы файла.
pub fn page_count(file_size: usize, page_size: usize) -> usize {
    if page_size == 0 {
        return 0;
    }
    file_size.div_ceil(page_size)
}

/// Задача 2. Режим отображения.
pub fn map_mode(writable: bool, shared: bool) -> &'static str {
    match (writable, shared) {
        (false, _) => "read-only",
        (true, true) => "write-shared",
        (true, false) => "write-private (COW)",
    }
}

/// Задача 3. Что видит читатель при COW.
pub fn cow_visible(writer_wrote: bool) -> &'static str {
    let _ = writer_wrote;
    "оригинал"
}

/// Задача 4. Выбор способа доступа.
pub fn access_choice(size_mb: u32, random_access: bool) -> &'static str {
    if size_mb > 32 && random_access {
        "mmap"
    } else {
        "read с буфером"
    }
}

/// Задача 5 со звёздочкой. Грязные страницы.
pub fn dirty_pages(writes: &[usize], page_size: usize) -> usize {
    if page_size == 0 {
        return 0;
    }
    let mut touched: Vec<usize> = writes.iter().map(|offset| offset / page_size).collect();
    touched.sort_unstable();
    touched.dedup();
    touched.len()
}

#[cfg(test)]
#[path = "../lesson_03_tests.rs"]
mod tests;
