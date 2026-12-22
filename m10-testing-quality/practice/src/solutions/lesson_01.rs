//! Эталонные решения задач урока 10.1.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_01`.

/// Задача 1. Треугольник существует, если сумма двух меньших сторон
/// больше большей и ни одна сторона не равна нулю.
pub fn triangle_kind(a: u32, b: u32, c: u32) -> &'static str {
    let mut sides = [a, b, c];
    sides.sort();
    let [low, middle, high] = sides;
    if low == 0 || u64::from(low) + u64::from(middle) <= u64::from(high) {
        "не треугольник"
    } else if a == b && b == c {
        "равносторонний"
    } else if a == b || b == c || a == c {
        "равнобедренный"
    } else {
        "разносторонний"
    }
}

/// Задача 2. Четыре диапазона и ветка для лишних баллов.
pub fn grade(score: u32) -> Option<&'static str> {
    match score {
        90..=100 => Some("отлично"),
        75..=89 => Some("хорошо"),
        60..=74 => Some("удовлетворительно"),
        0..=59 => Some("неудовлетворительно"),
        _ => None,
    }
}

/// Задача 3. Превышения считаются отдельно, «начатые» километры
/// округляются вверх делением.
pub fn shipping_cost(weight: u32, distance: u32) -> u32 {
    let over_weight = if weight > 5 { weight - 5 } else { 0 };
    let over_distance = if distance > 1000 { distance - 1000 } else { 0 };
    100 + over_weight * 50 + (over_distance + 499) / 500 * 30
}

/// Задача 4.
pub fn is_leap_year(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Задача 5 со звёздочкой. Таблица значений от большого к малому.
pub fn roman(number: u32) -> Option<String> {
    if number == 0 || number > 3999 {
        return None;
    }
    const TABLE: [(u32, &str); 13] = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut rest = number;
    let mut text = String::new();
    for (value, letters) in TABLE {
        while rest >= value {
            rest -= value;
            text.push_str(letters);
        }
    }
    Some(text)
}

#[cfg(test)]
#[path = "../lesson_01_tests.rs"]
mod tests;
