//! Тесты к задачам урока 21.1. «Что такое WebAssembly».

use super::*;

#[test]
fn page_bytes_multiplies_64k() {
    assert_eq!(page_bytes(1), 65_536);
    assert_eq!(page_bytes(2), 131_072);
}

#[test]
fn fits_in_memory_checks_capacity() {
    assert!(fits_in_memory(65_536, 1));
    assert!(!fits_in_memory(65_537, 1));
    assert!(!fits_in_memory(1, 0));
}

#[test]
fn pages_for_rounds_up() {
    assert_eq!(pages_for(65_536), 1);
    assert_eq!(pages_for(65_537), 2);
    assert_eq!(pages_for(0), 0);
}

#[test]
fn runtime_kind_names_hosts() {
    assert_eq!(runtime_kind("browser"), "песочница вкладки");
    assert_eq!(runtime_kind("node"), "Node.js: модуль как аддон");
    assert_eq!(runtime_kind("wasmtime"), "серверный рантайм");
    assert_eq!(runtime_kind("jvm"), "неизвестный хост");
}

#[test]
fn memory_growth_log_only_grows() {
    assert_eq!(
        memory_growth_log(1, &[100_000, 50_000, 100_000]),
        vec![2, 3, 4]
    );
    assert!(memory_growth_log(1, &[]).is_empty());
}
