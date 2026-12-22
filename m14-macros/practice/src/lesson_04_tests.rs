//! Тесты к задачам урока 14.4: derive-макросы (задачи 1–4).

use m14_derive::{Describe, FieldNames, TypeName, VariantNames};

#[derive(TypeName)]
struct Report;

#[derive(TypeName, FieldNames)]
#[allow(dead_code)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(TypeName, FieldNames)]
#[allow(dead_code)]
struct Reading {
    sensor: String,
    value: f64,
}

#[derive(TypeName, VariantNames)]
#[allow(dead_code)]
enum Color {
    Red,
    Green,
    Blue,
}

#[derive(TypeName, VariantNames)]
#[allow(dead_code)]
enum Direction {
    North,
    East,
}

#[derive(Debug, Describe)]
struct Sample {
    sensor: String,
    value: f64,
}

#[test]
fn type_name_returns_the_name_of_the_type() {
    assert_eq!(Report::type_name(), "Report");
    assert_eq!(Point::type_name(), "Point");
    assert_eq!(Color::type_name(), "Color");
}

#[test]
fn field_names_lists_the_fields_in_order() {
    assert_eq!(Point::field_names(), vec!["x", "y"]);
    assert_eq!(Reading::field_names(), vec!["sensor", "value"]);
}

#[test]
fn variant_names_lists_the_variants_in_order() {
    assert_eq!(Color::variant_names(), vec!["Red", "Green", "Blue"]);
    assert_eq!(Direction::variant_names(), vec!["North", "East"]);
}

#[test]
fn describe_lists_the_fields_and_their_values() {
    let sample = Sample {
        sensor: String::from("датчик 7"),
        value: 21.5,
    };

    assert_eq!(sample.describe(), "sensor: \"датчик 7\", value: 21.5");
}
