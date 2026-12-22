//! Тесты к задачам урока 24.4. «Slint».

use super::*;

#[test]
fn slint_element_names_parts() {
    assert_eq!(slint_element("component"), "компонент интерфейса");
    assert_eq!(slint_element("property"), "свойство с типом");
    assert_eq!(slint_element("binding"), "двусторонняя привязка <=>.");
    assert_eq!(slint_element("callback"), "обработчик события");
    assert_eq!(slint_element("style"), "элемент не описан");
}

#[test]
fn property_call_maps_directions() {
    assert_eq!(property_call("read"), "get_value()");
    assert_eq!(property_call("write"), "set_value(..)");
    assert_eq!(property_call("both"), "направление не описано");
}

#[test]
fn binding_kind_detects_direction() {
    assert_eq!(binding_kind("value <=> counter.text"), "двусторонняя");
    assert_eq!(binding_kind("text: \"0\""), "односторонняя");
    assert_eq!(binding_kind("font: 14px"), "связь не описана");
}

#[test]
fn gui_comparison_describes_frameworks() {
    assert_eq!(gui_comparison("egui"), "immediate: интерфейс каждый кадр");
    assert_eq!(gui_comparison("iced"), "Elm: модель и сообщения");
    assert_eq!(gui_comparison("slint"), "разметка .slint + свойства");
    assert_eq!(gui_comparison("gtk"), "фреймворк не описан");
}

#[test]
fn counter_property_walks_clicks() {
    let clicks = ["+", "+", "-"];
    assert_eq!(counter_property(0, &clicks), 1);
    assert_eq!(counter_property(5, &[]), 5);
}
