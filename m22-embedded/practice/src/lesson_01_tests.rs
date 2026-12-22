//! Тесты к задачам урока 22.1. «Мир без операционной системы».

use super::*;

#[test]
fn budget_verdict_checks_flash_then_ram() {
    assert_eq!(budget_verdict(256, 32, 180, 12), "помещается");
    assert_eq!(budget_verdict(256, 32, 300, 12), "не хватает flash");
    assert_eq!(budget_verdict(256, 32, 180, 64), "не хватает RAM");
}

#[test]
fn data_placement_splits_stack_and_static() {
    assert_eq!(data_placement(128), "стек");
    assert_eq!(data_placement(129), "статика или heapless");
}

#[test]
fn ecosystem_role_names_instruments() {
    assert_eq!(ecosystem_role("hal"), "embedded-hal: типажи периферии");
    assert_eq!(
        ecosystem_role("rtic"),
        "RTIC: конкурентность на прерываниях"
    );
    assert_eq!(ecosystem_role("embassy"), "Embassy: async-исполнитель");
    assert_eq!(ecosystem_role("defmt"), "defmt: компактный журнал");
    assert_eq!(ecosystem_role("tokio"), "инструмент не описан");
}

#[test]
fn practice_medium_names_carriers() {
    assert_eq!(
        practice_medium("board"),
        "плата: настоящая периферия и отказы"
    );
    assert_eq!(practice_medium("emulator"), "эмулятор: прошивка без железа");
    assert_eq!(practice_medium("pc"), "логика на ПК: cargo test без железа");
    assert_eq!(practice_medium("magic"), "неизвестный носитель");
}

#[test]
fn peripheral_map_formats_addresses() {
    let entries = [("GPIO", 0x5000_0000), ("UART", 0x4000_2000)];
    assert_eq!(peripheral_map(&entries), "GPIO@0x50000000, UART@0x40002000");
    assert_eq!(
        peripheral_map(&[("TIMER", 0x4000_A000)]),
        "TIMER@0x4000a000"
    );
}
