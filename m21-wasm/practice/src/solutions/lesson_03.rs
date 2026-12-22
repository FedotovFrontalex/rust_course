//! Эталонные решения задач урока 21.3. «Rust и JavaScript».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_03`.

/// Задача 1. Вызов экспорта.
pub fn js_call(name: &str, args: &[&str]) -> String {
    let list = args.join(", ");
    format!("{name}({list})")
}

/// Задача 2. Option через границу.
pub fn js_of_option(value: Option<u32>) -> String {
    match value {
        Some(number) => number.to_string(),
        None => String::from("undefined"),
    }
}

/// Задача 3. Карта js-sys.
pub fn js_sys_map(kind: &str) -> &'static str {
    match kind {
        "math" => "Math: min, max, случайные числа",
        "json" => "JSON.parse и stringify",
        "date" => "Date: метки времени",
        _ => "встроенный объект не описан",
    }
}

/// Задача 4. Карта web-sys.
pub fn web_sys_api(kind: &str) -> &'static str {
    match kind {
        "window" => "объект окна",
        "document" => "DOM: элементы и события",
        "fetch" => "HTTP-запросы",
        "storage" => "localStorage",
        _ => "неизвестное браузерное API",
    }
}

/// Задача 5 со звёздочкой. Какие типы проходят свободно.
pub fn free_type(kind: &str) -> bool {
    matches!(kind, "u32" | "i32" | "f64" | "bool")
}

#[cfg(test)]
#[path = "../lesson_03_tests.rs"]
mod tests;
