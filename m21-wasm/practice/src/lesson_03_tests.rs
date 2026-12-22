//! Тесты к задачам урока 21.3. «Rust и JavaScript».

use super::*;

#[test]
fn js_call_formats_invocation() {
    let args = ["2", "3"];
    assert_eq!(js_call("add", &args), "add(2, 3)");
    assert_eq!(js_call("tick", &[]), "tick()");
}

#[test]
fn js_of_option_maps_null() {
    assert_eq!(js_of_option(Some(7)), "7");
    assert_eq!(js_of_option(None), "undefined");
}

#[test]
fn js_sys_map_covers_builtins() {
    assert_eq!(js_sys_map("json"), "JSON.parse и stringify");
    assert_eq!(js_sys_map("localStorage"), "встроенный объект не описан");
}

#[test]
fn web_sys_api_covers_browser() {
    assert_eq!(web_sys_api("fetch"), "HTTP-запросы");
    assert_eq!(web_sys_api("Math"), "неизвестное браузерное API");
}

#[test]
fn free_type_splits_numbers_and_copies() {
    assert!(free_type("f64"));
    assert!(free_type("bool"));
    assert!(!free_type("String"));
    assert!(!free_type("Json"));
    assert!(!free_type("char*"));
}
