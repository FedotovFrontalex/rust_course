//! Задачи урока 21.3. «Rust и JavaScript».
//!
//! Проверка из папки `practice`: `cargo test lesson_03`.
//!
//! Экспорт, импорт и карты крейтов — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Вызов экспорта.
#[allow(unused_variables)]
pub fn js_call(name: &str, args: &[&str]) -> String {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Option через границу.
#[allow(unused_variables)]
pub fn js_of_option(value: Option<u32>) -> String {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Карта js-sys.
#[allow(unused_variables)]
pub fn js_sys_map(kind: &str) -> &'static str {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Карта web-sys.
#[allow(unused_variables)]
pub fn web_sys_api(kind: &str) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Какие типы проходят свободно.
#[allow(unused_variables)]
pub fn free_type(kind: &str) -> bool {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_03_tests.rs"]
mod tests;
