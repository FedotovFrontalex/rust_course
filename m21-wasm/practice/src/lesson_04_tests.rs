//! Тесты к задачам урока 21.4. «Обмен данными».

use super::*;

#[test]
fn memory_footprint_counts_utf8_bytes() {
    assert_eq!(memory_footprint(&["привет"]), 12);
    let pair = ["a", "b"];
    assert_eq!(memory_footprint(&pair), 2);
    assert_eq!(memory_footprint(&[]), 0);
}

#[test]
fn copy_cost_multiplies_calls() {
    assert_eq!(copy_cost(100, 12), 1200);
    assert_eq!(copy_cost(0, 12), 0);
}

#[test]
fn js_type_of_maps_types() {
    assert_eq!(js_type_of("u32"), "number");
    assert_eq!(js_type_of("String"), "string");
    assert_eq!(js_type_of("Vec<u8>"), "Uint8Array");
    assert_eq!(js_type_of("JsValue"), "object");
    assert_eq!(js_type_of("char"), "неизвестный тип");
}

#[test]
fn object_json_builds_fields() {
    assert_eq!(
        object_json("demo", 1),
        "{\"name\": \"demo\", \"version\": 1}"
    );
}

#[test]
fn batch_total_counts_overhead_once() {
    assert_eq!(batch_total(100, 8, 64), 864);
    assert_eq!(batch_total(0, 8, 64), 64);
}
