//! Задачи урока 3.4. `match`.
//!
//! Проверка из папки `practice`: `cargo test lesson_04`.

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

/// Задача 1. Сигнал светофора.
///
/// Верните действие: `Red` — «стой», `Yellow` — «приготовься»,
/// `Green` — «езжай».
///
/// Пример: `light_action(TrafficLight::Green)` возвращает «езжай».
pub fn light_action(light: TrafficLight) -> &'static str {
    // TODO: напишите match с веткой для каждого варианта
    todo!()
}

/// Задача 2. Площадь фигуры.
///
/// Верните площадь фигуры. Число π — константа `std::f64::consts::PI`.
///
/// Пример: площадь квадрата со стороной 3 равна 9.
#[allow(unused_variables)]
pub fn area(shape: &Shape) -> f64 {
    // TODO: match shape { Shape::Circle { radius } => ..., ... }
    todo!()
}

/// Задача 3. Число, которого может не быть.
///
/// Верните строку «число N» для `Some(N)` и «числа нет» для `None`.
///
/// Пример: `describe_number(Some(5))` возвращает «число 5».
#[allow(unused_variables)]
pub fn describe_number(value: Option<i32>) -> String {
    // TODO: match value { Some(number) => ..., None => ... }
    todo!()
}

/// Задача 4. Время года.
///
/// 12, 1, 2 — «зима»; 3, 4, 5 — «весна»; 6, 7, 8 — «лето»;
/// 9, 10, 11 — «осень»; для других чисел — «нет такого месяца».
///
/// Пример: `season(2)` возвращает «зима».
#[allow(unused_variables)]
pub fn season(month: u32) -> &'static str {
    // TODO: match month с числовыми образцами и веткой _
    todo!()
}

/// Задача 5 со звёздочкой. Наибольшее из двух, которых может не быть.
///
/// Верните большее из чисел, если есть оба; единственное число,
/// если есть одно; `None`, если чисел нет.
///
/// Пример: для `Some(3)` и `Some(9)` функция возвращает `Some(9)`.
#[allow(unused_variables)]
pub fn max_option(first: Option<i32>, second: Option<i32>) -> Option<i32> {
    // TODO: match (first, second) с образцами вида (Some(a), Some(b))
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_04_tests.rs"]
mod tests;
