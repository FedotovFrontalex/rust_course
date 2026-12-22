//! Тесты к задачам урока 24.3. «iced».

use super::*;

#[test]
fn elm_part_names_sections() {
    assert_eq!(elm_part("state"), "всё состояние приложения");
    assert_eq!(elm_part("message"), "события: нажатия, ввод");
    assert_eq!(elm_part("update"), "обработка сообщения: новая модель");
    assert_eq!(elm_part("view"), "дерево виджетов из модели");
    assert_eq!(elm_part("css"), "часть не описана");
}

#[test]
fn apply_walks_the_automaton() {
    let mut value = 0;
    apply(&mut value, CounterMessage::Bump);
    apply(&mut value, CounterMessage::Bump);
    assert_eq!(value, 2);
    apply(&mut value, CounterMessage::Reset);
    assert_eq!(value, 0);
}

#[test]
fn message_from_maps_events() {
    assert_eq!(message_from("button_bump"), Some(CounterMessage::Bump));
    assert_eq!(message_from("button_reset"), Some(CounterMessage::Reset));
    assert_eq!(message_from("hover"), None);
}

#[test]
fn iced_side_names_externals() {
    assert_eq!(iced_side("command"), "задача исполнителю: файл, данные");
    assert_eq!(iced_side("subscription"), "внешние события: таймер, окно");
    assert_eq!(iced_side("plugin"), "сторона не описана");
}

#[test]
fn replay_reproduces_history() {
    let messages = [
        CounterMessage::Bump,
        CounterMessage::Bump,
        CounterMessage::Reset,
        CounterMessage::Bump,
    ];
    assert_eq!(replay(0, &messages), 1);
    assert_eq!(replay(5, &[]), 5);
}
