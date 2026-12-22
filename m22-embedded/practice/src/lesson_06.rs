//! Задачи урока 22.6. «Конкурентность без потоков».
//!
//! Проверка из папки `practice`: `cargo test lesson_06`.
//!
//! Выбор модели и спавн — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Выбор фреймворка.
#[allow(unused_variables)]
pub fn framework_choice(realtime_deadlines: bool, async_style: bool) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Спавн задач Embassy.
#[allow(unused_variables)]
pub fn embassy_spawn(names: &[&str]) -> Vec<String> {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Модель ресурсов.
#[allow(unused_variables)]
pub fn resource_owner(owner: &str) -> &'static str {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Ожидание без блокировки.
#[allow(unused_variables)]
pub fn async_sleep(kind: &str) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Отчёт дедлайнов.
#[allow(unused_variables)]
pub fn deadline_report(tasks: &[(&str, u32, u32)]) -> Vec<String> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_06_tests.rs"]
mod tests;
