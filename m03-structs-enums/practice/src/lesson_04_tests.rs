//! Тесты к задачам урока 3.4.

use super::*;

#[test]
fn light_action_names_every_light() {
    assert_eq!(light_action(TrafficLight::Red), "стой");
    assert_eq!(light_action(TrafficLight::Yellow), "приготовься");
    assert_eq!(light_action(TrafficLight::Green), "езжай");
}

#[test]
fn area_handles_every_shape() {
    let square = Shape::Square(3.0);
    assert!((area(&square) - 9.0).abs() < 0.0001);
    let circle = Shape::Circle { radius: 2.0 };
    assert!((area(&circle) - 12.5664).abs() < 0.001);
    let rectangle = Shape::Rectangle {
        width: 4.0,
        height: 5.0,
    };
    assert!((area(&rectangle) - 20.0).abs() < 0.0001);
}

#[test]
fn describe_number_covers_both_variants() {
    assert_eq!(describe_number(Some(5)), "число 5");
    assert_eq!(describe_number(Some(-2)), "число -2");
    assert_eq!(describe_number(None), "числа нет");
}

#[test]
fn season_maps_months() {
    assert_eq!(season(2), "зима");
    assert_eq!(season(12), "зима");
    assert_eq!(season(4), "весна");
    assert_eq!(season(7), "лето");
    assert_eq!(season(10), "осень");
    assert_eq!(season(13), "нет такого месяца");
    assert_eq!(season(0), "нет такого месяца");
}

#[test]
fn max_option_compares_present_values() {
    assert_eq!(max_option(Some(3), Some(9)), Some(9));
    assert_eq!(max_option(Some(8), Some(2)), Some(8));
    assert_eq!(max_option(None, Some(4)), Some(4));
    assert_eq!(max_option(Some(1), None), Some(1));
    assert_eq!(max_option(None, None), None);
}
