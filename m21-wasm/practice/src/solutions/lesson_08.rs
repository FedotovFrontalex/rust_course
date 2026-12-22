//! Эталонные решения задач урока 21.8. «WASI и серверный Wasm».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_08`.

/// Задача 1. Цель WASI.
pub fn wasi_target(new_style: bool) -> &'static str {
    // Имя wasm32-wasi переименовано в wasm32-wasip1 с Rust 1.78.
    if new_style {
        "wasm32-wasip1"
    } else {
        "wasm32-wasi"
    }
}

/// Задача 2. Права модуля.
pub fn has_rights(rights: &[&str], needed: &str) -> bool {
    rights.contains(&needed)
}

/// Задача 3. Уровень интерфейса.
pub fn interface_level(kind: &str) -> &'static str {
    match kind {
        "core" => "функции с числами и памятью (уроки 21.1 и 21.4)",
        "component" => "интерфейсы WIT: строки и структуры без ручного клея",
        _ => "уровень не описан",
    }
}

/// Задача 4. Жизненный цикл Wasmtime.
pub fn runtime_order(steps: &[&str]) -> bool {
    let reference = ["Engine", "Module", "Store", "Instance"];
    steps == reference
}

/// Задача 5 со звёздочкой. Изоляция плагинов.
pub fn sandbox_report(plugins: &[(&str, &[&str])]) -> Vec<String> {
    let mut result = Vec::new();
    for (name, rights) in plugins {
        if rights.is_empty() {
            result.push(format!("{name}: без прав"));
        }
    }
    for (name, rights) in plugins {
        if !rights.is_empty() {
            result.push(format!("{name}: {} прав", rights.len()));
        }
    }
    result
}

#[cfg(test)]
#[path = "../lesson_08_tests.rs"]
mod tests;
