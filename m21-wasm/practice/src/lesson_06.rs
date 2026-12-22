//! Задачи урока 21.6. «Фреймворки».
//!
//! Проверка из папки `practice`: `cargo test lesson_06`.
//!
//! Модели реактивности и разницы — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Модель реактивности.
#[allow(unused_variables)]
pub fn reactivity_scope(kind: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Узлы виртуального дерева.
#[allow(unused_variables)]
pub fn vdom_nodes(width: u32, depth: u32) -> u64 {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Стоимость разницы.
#[allow(unused_variables)]
pub fn diff_cost(old: &[u32], new: &[u32]) -> usize {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Платформы фреймворка.
#[allow(unused_variables)]
pub fn target_of(framework: &str) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Обновления сигнала.
#[allow(unused_variables)]
pub fn signal_updates(values: &[u32]) -> u32 {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_06_tests.rs"]
mod tests;
