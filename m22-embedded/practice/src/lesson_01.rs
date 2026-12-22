//! Задачи урока 22.1. «Мир без операционной системы».
//!
//! Проверка из папки `practice`: `cargo test lesson_01`.
//!
//! Бюджеты и карты периферии — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Вердикт бюджета.
#[allow(unused_variables)]
pub fn budget_verdict(flash_kb: u32, ram_kb: u32, firmware_kb: u32, globals_kb: u32) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Куда положить данные.
#[allow(unused_variables)]
pub fn data_placement(size_bytes: usize) -> &'static str {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Роль инструмента.
#[allow(unused_variables)]
pub fn ecosystem_role(kind: &str) -> &'static str {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Носитель практики.
#[allow(unused_variables)]
pub fn practice_medium(kind: &str) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Карта периферии.
#[allow(unused_variables)]
pub fn peripheral_map(entries: &[(&str, u32)]) -> String {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_01_tests.rs"]
mod tests;
