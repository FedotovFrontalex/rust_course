//! Тесты к задачам урока 22.2. «`no_std`».

use super::*;

#[test]
fn std_layers_names_parts() {
    assert_eq!(std_layers("core"), "язык и примитивы: есть всегда");
    assert_eq!(std_layers("alloc"), "коллекции: нужен аллокатор");
    assert_eq!(std_layers("std"), "ОС: файлы, сеть, потоки");
    assert_eq!(std_layers("wasm"), "слой не описан");
}

#[test]
fn has_without_os_splits_layers() {
    assert!(has_without_os("slice"));
    assert!(has_without_os("Option"));
    assert!(!has_without_os("std::net"));
    assert!(!has_without_os("HashMap"));
}

#[test]
fn panic_handler_role_names_variants() {
    assert_eq!(
        panic_handler_role("required"),
        "обязателен: без него no_std не соберётся"
    );
    assert_eq!(panic_handler_role("restart"), "роль не описана");
}

#[test]
fn entry_point_names_sources() {
    assert_eq!(entry_point("std_main"), "fn main: зовёт ОС");
    assert_eq!(
        entry_point("no_main"),
        "#![no_main]: точку даёт cortex-m-rt"
    );
    assert_eq!(entry_point("irq"), "не описано");
}

#[test]
fn memory_x_summary_builds_map() {
    let lines = ["FLASH : ORIGIN = 0x08000000", "RAM : ORIGIN = 0x20000000"];
    assert_eq!(memory_x_summary(&lines), "FLASH@0x08000000, RAM@0x20000000");
}
