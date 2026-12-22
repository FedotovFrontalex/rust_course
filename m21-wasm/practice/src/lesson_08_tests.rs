//! Тесты к задачам урока 21.8. «WASI и серверный Wasm».

use super::*;

#[test]
fn wasi_target_names_styles() {
    assert_eq!(wasi_target(true), "wasm32-wasip1");
    assert_eq!(wasi_target(false), "wasm32-wasi");
}

#[test]
fn has_rights_checks_descriptors() {
    let rights = ["stdin", "clock"];
    assert!(has_rights(&rights, "stdin"));
    assert!(!has_rights(&["clock"], "files"));
    assert!(!has_rights(&[], "stdin"));
}

#[test]
fn interface_level_distinguishes_wit() {
    assert_eq!(
        interface_level("component"),
        "интерфейсы WIT: строки и структуры без ручного клея"
    );
    assert_eq!(interface_level("graphql"), "уровень не описан");
}

#[test]
fn runtime_order_checks_sequence() {
    let right = ["Engine", "Module", "Store", "Instance"];
    assert!(runtime_order(&right));
    let wrong = ["Engine", "Store", "Module", "Instance"];
    assert!(!runtime_order(&wrong));
}

#[test]
fn sandbox_report_puts_rightless_first() {
    let plugins = [("переводчик", &["stdin"] as &[&str]), ("калькулятор", &[])];
    assert_eq!(
        sandbox_report(&plugins),
        vec![
            String::from("калькулятор: без прав"),
            String::from("переводчик: 1 прав"),
        ]
    );
    assert!(sandbox_report(&[]).is_empty());
}
