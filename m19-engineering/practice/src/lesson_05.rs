//! Задачи урока 19.5. «Кроссплатформенность».
//!
//! Проверка из папки `practice`: `cargo test lesson_05`.
//!
//! Тройки и платформенные ветки — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Семейство платформы.
#[allow(unused_variables)]
pub fn os_family(target_os: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Разбор целевой тройки.
#[allow(unused_variables)]
pub fn triple_summary(triple: &str) -> String {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Команда rustup.
#[allow(unused_variables)]
pub fn rustup_command(target: &str) -> String {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Нужна ли кросс-сборка.
#[allow(unused_variables)]
pub fn needs_cross(host: &str, target: &str) -> bool {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Отчёт платформ.
#[allow(unused_variables)]
pub fn platform_report(host: &str, targets: &[&str]) -> Vec<String> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_05_tests.rs"]
mod tests;
