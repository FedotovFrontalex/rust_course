//! Эталонные решения задач урока 21.4. «Обмен данными».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_04`.

/// Задача 1. Байты через границу.
pub fn memory_footprint(strings: &[&str]) -> usize {
    strings.iter().map(|text| text.len()).sum()
}

/// Задача 2. Цена поштучных вызовов.
pub fn copy_cost(calls: u32, per_call_bytes: usize) -> usize {
    calls as usize * per_call_bytes
}

/// Задача 3. JS-представление типа.
pub fn js_type_of(kind: &str) -> &'static str {
    match kind {
        "u32" | "f64" => "number",
        "String" => "string",
        "Vec<u8>" => "Uint8Array",
        "JsValue" => "object",
        _ => "неизвестный тип",
    }
}

/// Задача 4. Объект без JSON-строки.
pub fn object_json(name: &str, version: u32) -> String {
    format!("{{\"name\": \"{name}\", \"version\": {version}}}")
}

/// Задача 5 со звёздочкой. Байт пакетного вызова.
pub fn batch_total(items: u32, per_item_bytes: usize, overhead_bytes: usize) -> usize {
    overhead_bytes + items as usize * per_item_bytes
}

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;
