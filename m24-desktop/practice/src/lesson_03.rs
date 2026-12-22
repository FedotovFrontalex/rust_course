//! Задачи урока 24.3. «iced».
//!
//! Проверка из папки `practice`: `cargo test lesson_03`.
//!
//! Elm-архитектура и сообщения — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Части Elm-архитектуры.
#[allow(unused_variables)]
pub fn elm_part(part: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Сообщения счётчика — дано.
#[derive(Debug, Clone, PartialEq)]
pub enum CounterMessage {
    Bump,
    Reset,
}

/// Задача 2. Автомат счётчика.
#[allow(unused_variables)]
pub fn apply(state: &mut u32, message: CounterMessage) {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Сообщение по событию.
#[allow(unused_variables)]
pub fn message_from(event: &str) -> Option<CounterMessage> {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Команды и подписки.
#[allow(unused_variables)]
pub fn iced_side(kind: &str) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. История сообщений.
#[allow(unused_variables)]
pub fn replay(initial: u32, messages: &[CounterMessage]) -> u32 {
    // TODO: решите задачу 5
    todo!("решите задачu 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_03_tests.rs"]
mod tests;
