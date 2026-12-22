//! Задачи урока 23.7. «Демоны и службы».
//!
//! Проверка из папки `practice`: `cargo test lesson_07`.
//!
//! Политики и привилегии — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Кто демонизирует.
#[allow(unused_variables)]
pub fn daemonizer(platform: &str, has_systemd: bool) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Политика перезапуска.
#[allow(unused_variables)]
pub fn restart_policy(exit_code: i32) -> &'static str {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Проверка привилегий.
#[allow(unused_variables)]
pub fn privilege_ok(user: &str, writes_root: bool) -> bool {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Команда управления.
#[allow(unused_variables)]
pub fn systemctl_command(action: &str, unit: &str) -> String {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Проблемы unit-файла.
#[allow(unused_variables)]
pub fn unit_problems(has_user: bool, has_restart: bool, writes_root_dirs: bool) -> Vec<String> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_07_tests.rs"]
mod tests;
