//! Задачи урока 24.8. «Сборка и распространение».
//!
//! Проверка из папки `practice`: `cargo test lesson_08`.
//!
//! Метаданные и релиз — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Инсталлятор по платформе.
#[allow(unused_variables)]
pub fn installer_for(platform: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Метаданные совпадают.
#[allow(unused_variables)]
pub fn metadata_ok(cargo_version: &str, platform_version: &str) -> bool {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Проверка подписи.
#[allow(unused_variables)]
pub fn signature_verdict(signed: bool, publisher_known: bool) -> &'static str {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Канал обновлений.
#[allow(unused_variables)]
pub fn update_channel(current: &str, latest: &str) -> String {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Готовность релиза.
#[allow(unused_variables)]
pub fn release_readiness(tests_ok: bool, signed: bool, metadata_ok: bool) -> Vec<String> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_08_tests.rs"]
mod tests;
