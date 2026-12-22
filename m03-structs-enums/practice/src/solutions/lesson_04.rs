//! Эталонные решения задач урока 3.4.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_04`.

use std::f64::consts::PI;

/// Сигнал светофора.
pub enum TrafficLight {
    Red,
    Yellow,
    Green,
}

/// Геометрическая фигура.
pub enum Shape {
    Circle {
        radius: f64,
    },
    Rectangle {
        width: f64,
        height: f64,
    },
    Square(f64),
}

/// Задача 1.
pub fn light_action(light: TrafficLight) -> &'static str {
    match light {
        TrafficLight::Red => "стой",
        TrafficLight::Yellow => "приготовься",
        TrafficLight::Green => "езжай",
    }
}

/// Задача 2.
pub fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle { radius } => PI * radius * radius,
        Shape::Rectangle { width, height } => width * height,
        Shape::Square(side) => side * side,
    }
}

/// Задача 3.
pub fn describe_number(value: Option<i32>) -> String {
    match value {
        Some(number) => format!("число {}", number),
        None => String::from("числа нет"),
    }
}

/// Задача 4.
pub fn season(month: u32) -> &'static str {
    match month {
        12 => "зима",
        1 => "зима",
        2 => "зима",
        3 => "весна",
        4 => "весна",
        5 => "весна",
        6 => "лето",
        7 => "лето",
        8 => "лето",
        9 => "осень",
        10 => "осень",
        11 => "осень",
        _ => "нет такого месяца",
    }
}

/// Задача 5.
pub fn max_option(first: Option<i32>, second: Option<i32>) -> Option<i32> {
    match (first, second) {
        (Some(a), Some(b)) => {
            if a >= b {
                Some(a)
            } else {
                Some(b)
            }
        }
        (Some(a), None) => Some(a),
        (None, other) => other,
    }
}

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;
