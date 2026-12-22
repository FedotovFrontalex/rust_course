//! Тесты к задачам урока 22.8. «Отладка и надёжность».

use super::*;

#[test]
fn debug_tool_names_instruments() {
    assert_eq!(debug_tool("flash"), "cargo flash: сборка и загрузка");
    assert_eq!(
        debug_tool("debugger"),
        "точки останова в редакторе через probe-rs"
    );
    assert_eq!(debug_tool("rtt"), "журнал defmt в реальном времени");
    assert_eq!(debug_tool("magic"), "инструмент не описан");
}

#[test]
fn watchdog_ok_checks_gaps() {
    let steady = [100, 100, 100];
    assert!(watchdog_ok(&steady, 200));
    let late = [100, 300];
    assert!(!watchdog_ok(&late, 200));
    assert!(watchdog_ok(&[], 200));
}

#[test]
fn firmware_verdict_compares_limit() {
    assert_eq!(firmware_verdict(180, 256), "в лимите: 180 КБ");
    assert_eq!(firmware_verdict(300, 256), "превышение: 44 КБ");
}

#[test]
fn test_layer_names_layers() {
    assert_eq!(test_layer("logic"), "конечный автомат: cargo test");
    assert_eq!(
        test_layer("mock"),
        "embedded-hal-mock: драйвер против заглушек шины"
    );
    assert_eq!(test_layer("hardware"), "плата: вручную, настоящие отказы");
    assert_eq!(test_layer("dns"), "слои не описаны");
}

#[test]
fn missed_feeds_counts_overruns() {
    let gaps = [100, 300, 150];
    assert_eq!(missed_feeds(&gaps, 200), 1);
    assert_eq!(missed_feeds(&[], 200), 0);
    let fine = [100, 100];
    assert_eq!(missed_feeds(&fine, 200), 0);
}
