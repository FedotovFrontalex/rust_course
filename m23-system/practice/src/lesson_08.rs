//! Задачи урока 23.8. «Диагностика».
//!
//! Проверка из папки `practice`: `cargo test lesson_08`.
//!
//! Инструменты и лимиты — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Инструмент по вопросу.
#[allow(unused_variables)]
pub fn diag_tool(question: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Утечка по strace.
#[allow(unused_variables)]
pub fn leak_suspected(opens: u32, closes: u32, tolerance: u32) -> bool {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Дескриптор под RAII.
#[allow(unused_variables)]
pub fn descriptor_safe(kind: &str) -> &'static str {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Диагностика до или после.
#[allow(unused_variables)]
pub fn diag_order(step: &str) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Лимит дескрипторов.
#[allow(unused_variables)]
pub fn descriptor_headroom(limit: u32, open_now: u32, per_request: u32) -> u32 {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_08_tests.rs"]
mod tests;
