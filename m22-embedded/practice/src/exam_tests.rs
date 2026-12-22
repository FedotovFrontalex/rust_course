//! Тесты к практическим задачам экзамена Модуля 22.

use super::*;

#[test]
fn budget_verdict_checks_flash_then_ram() {
    assert_eq!(budget_verdict(256, 32, 180, 12), "помещается");
    assert_eq!(budget_verdict(256, 32, 300, 12), "не хватает flash");
    assert_eq!(budget_verdict(256, 32, 180, 64), "не хватает RAM");
}

#[test]
fn i2c_address_ok_gates_reserved() {
    assert!(i2c_address_ok(0x48));
    assert!(!i2c_address_ok(0x00));
    assert!(!i2c_address_ok(0x78));
}

#[test]
fn step_walks_the_fan_automaton() {
    assert_eq!(step(&FanState::Off, &FanEvent::Next), FanState::Low);
    assert_eq!(step(&FanState::Low, &FanEvent::Next), FanState::High);
    assert_eq!(step(&FanState::High, &FanEvent::Next), FanState::Off);
    assert_eq!(step(&FanState::Low, &FanEvent::Stop), FanState::Off);
}

#[test]
fn watchdog_ok_checks_gaps() {
    let steady = [100, 100, 100];
    assert!(watchdog_ok(&steady, 200));
    let late = [100, 300];
    assert!(!watchdog_ok(&late, 200));
    assert!(watchdog_ok(&[], 200));
}
