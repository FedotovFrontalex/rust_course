//! Задачи урока 22.7. «Память».
//!
//! Проверка из папки `practice`: `cargo test lesson_07`.
//!
//! Бюджеты и ёмкости — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Коллекции heapless.
#[allow(unused_variables)]
pub fn heapless_cap(kind: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Влезает ли в статику.
#[allow(unused_variables)]
pub fn fits_in_static(size_bytes: usize, static_budget: usize) -> bool {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Цена аллокаций.
#[allow(unused_variables)]
pub fn alloc_cost(n_allocs: u32, per_alloc_us: u32) -> u32 {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Поведение при переполнении.
#[allow(unused_variables)]
pub fn overflow_behavior(kind: &str) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Бюджет RAM.
#[allow(unused_variables)]
pub fn ram_budget(globals: &[(&str, usize)]) -> usize {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_07_tests.rs"]
mod tests;
