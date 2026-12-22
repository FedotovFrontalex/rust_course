//! Задачи урока 23.3. «Отображение файлов в память».
//!
//! Проверка из папки `practice`: `cargo test lesson_03`.
//!
//! Страницы и режимы — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Страницы файла.
#[allow(unused_variables)]
pub fn page_count(file_size: usize, page_size: usize) -> usize {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Режим отображения.
#[allow(unused_variables)]
pub fn map_mode(writable: bool, shared: bool) -> &'static str {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Что видит читатель при COW.
#[allow(unused_variables)]
pub fn cow_visible(writer_wrote: bool) -> &'static str {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Выбор способа доступа.
#[allow(unused_variables)]
pub fn access_choice(size_mb: u32, random_access: bool) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Грязные страницы.
#[allow(unused_variables)]
pub fn dirty_pages(writes: &[usize], page_size: usize) -> usize {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_03_tests.rs"]
mod tests;
