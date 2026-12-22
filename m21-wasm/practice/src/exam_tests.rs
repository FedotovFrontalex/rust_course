//! Тесты к практическим задачам экзамена Модуля 21.

use super::*;

#[test]
fn page_bytes_multiplies_64k() {
    assert_eq!(page_bytes(1), 65_536);
    assert_eq!(page_bytes(2), 131_072);
}

#[test]
fn pages_for_rounds_up() {
    assert_eq!(pages_for(65_536), 1);
    assert_eq!(pages_for(65_537), 2);
    assert_eq!(pages_for(0), 0);
}

#[test]
fn esm_import_builds_statement() {
    let exports = ["add", "mul"];
    assert_eq!(
        esm_import("demo", &exports),
        "import init, { add, mul } from './demo.js';"
    );
    assert_eq!(esm_import("demo", &[]), "import init from './demo.js';");
}

#[test]
fn js_of_option_maps_null() {
    assert_eq!(js_of_option(Some(7)), "7");
    assert_eq!(js_of_option(None), "undefined");
}

#[test]
fn copy_cost_multiplies_calls() {
    assert_eq!(copy_cost(100, 12), 1200);
    assert_eq!(copy_cost(0, 12), 0);
}
