//! Тесты к задачам урока 22.5. «Прерывания и таймеры».

use super::*;

#[test]
fn can_complete_checks_deadline() {
    assert!(can_complete(100, 40));
    assert!(!can_complete(100, 150));
    assert!(can_complete(0, 0));
}

#[test]
fn section_ok_guards_length() {
    assert_eq!(section_ok(10, 200), "допустимо");
    assert_eq!(section_ok(300, 200), "длинно: обработчик опоздает");
}

#[test]
fn priority_order_checks_ascending() {
    assert!(priority_order(&[0, 1, 2]));
    assert!(priority_order(&[5]));
    assert!(!priority_order(&[2, 1]));
}

#[test]
fn step_walks_the_fan_automaton() {
    assert_eq!(step(&FanState::Off, &FanEvent::Next), FanState::Low);
    assert_eq!(step(&FanState::Low, &FanEvent::Next), FanState::High);
    assert_eq!(step(&FanState::High, &FanEvent::Next), FanState::Off);
    assert_eq!(step(&FanState::High, &FanEvent::Stop), FanState::Off);
}

#[test]
fn timer_ticks_rounds_up() {
    assert_eq!(timer_ticks(100, 20), 5);
    assert_eq!(timer_ticks(101, 20), 6);
    assert_eq!(timer_ticks(100, 0), 0);
}
