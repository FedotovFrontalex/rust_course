//! Эталонные решения задач урока 24.3. «iced».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_03`.

/// Задача 1. Части Elm-архитектуры.
pub fn elm_part(part: &str) -> &'static str {
    match part {
        "state" => "всё состояние приложения",
        "message" => "события: нажатия, ввод",
        "update" => "обработка сообщения: новая модель",
        "view" => "дерево виджетов из модели",
        _ => "часть не описана",
    }
}

/// Сообщения счётчика — дано.
#[derive(Debug, Clone, PartialEq)]
pub enum CounterMessage {
    Bump,
    Reset,
}

/// Задача 2. Автомат счётчика.
pub fn apply(state: &mut u32, message: CounterMessage) {
    match message {
        CounterMessage::Bump => *state += 1,
        CounterMessage::Reset => *state = 0,
    }
}

/// Задача 3. Сообщение по событию.
pub fn message_from(event: &str) -> Option<CounterMessage> {
    match event {
        "button_bump" => Some(CounterMessage::Bump),
        "button_reset" => Some(CounterMessage::Reset),
        _ => None,
    }
}

/// Задача 4. Команды и подписки.
pub fn iced_side(kind: &str) -> &'static str {
    match kind {
        "command" => "задача исполнителю: файл, данные",
        "subscription" => "внешние события: таймер, окно",
        _ => "сторона не описана",
    }
}

/// Задача 5 со звёздочкой. История сообщений.
pub fn replay(initial: u32, messages: &[CounterMessage]) -> u32 {
    let mut state = initial;
    for message in messages {
        apply(&mut state, message.clone());
    }
    state
}

#[cfg(test)]
#[path = "../lesson_03_tests.rs"]
mod tests;
