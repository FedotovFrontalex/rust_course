//! Эталонные решения задач урока 24.4. «Slint».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_04`.

/// Задача 1. Элементы Slint.
pub fn slint_element(element: &str) -> &'static str {
    match element {
        "component" => "компонент интерфейса",
        "property" => "свойство с типом",
        "binding" => "двусторонняя привязка <=>.",
        "callback" => "обработчик события",
        _ => "элемент не описан",
    }
}

/// Задача 2. Свойство из Rust.
pub fn property_call(direction: &str) -> &'static str {
    match direction {
        "read" => "get_value()",
        "write" => "set_value(..)",
        _ => "направление не описано",
    }
}

/// Задача 3. Модель связей.
pub fn binding_kind(text: &str) -> &'static str {
    if text.contains("<=>") {
        "двусторонняя"
    } else if text.contains(": \"") {
        "односторонняя"
    } else {
        "связь не описана"
    }
}

/// Задача 4. Сравнение фреймворков.
pub fn gui_comparison(framework: &str) -> &'static str {
    match framework {
        "egui" => "immediate: интерфейс каждый кадр",
        "iced" => "Elm: модель и сообщения",
        "slint" => "разметка .slint + свойства",
        _ => "фреймворк не описан",
    }
}

/// Задача 5 со звёздочкой. Счётчик через свойства.
pub fn counter_property(current: i32, clicks: &[&str]) -> i32 {
    let mut value = current;
    for click in clicks {
        match *click {
            "+" => value += 1,
            "-" => value -= 1,
            _ => {}
        }
    }
    value
}

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;
