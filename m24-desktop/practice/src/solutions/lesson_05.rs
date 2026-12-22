//! Эталонные решения задач урока 24.5. «Tauri».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_05`.

/// Задача 1. Части Tauri.
pub fn tauri_part(part: &str) -> &'static str {
    match part {
        "webview" => "интерфейс: HTML/JS/CSS",
        "core" => "ядро: логика и системный доступ",
        "command" => "IPC-вызов Rust из JS",
        "event" => "двусторонние события",
        _ => "часть не описана",
    }
}

/// Задача 2. Команда по имени.
pub fn command_shape(name: &str, args: &[(&str, &str)]) -> String {
    if args.is_empty() {
        return format!("invoke('{name}')");
    }
    let pairs: Vec<String> = args
        .iter()
        .map(|(key, value)| format!("{key}: {value}"))
        .collect();
    format!("invoke('{name}', {{ {} }})", pairs.join(", "))
}

/// Задача 3. Модель полномочий.
pub fn permission_granted(allowed: &[&str], requested: &str) -> &'static str {
    if allowed.is_empty() {
        return "запрещено: по умолчанию ничего";
    }
    if allowed.contains(&requested) {
        "разрешено"
    } else {
        "запрещено: не в capabilities"
    }
}

/// Задача 4. Размер приложения.
pub fn app_size(with_browser: bool) -> &'static str {
    if with_browser {
        "единицы МБ"
    } else {
        "десятки–сотни МБ"
    }
}

/// Задача 5 со звёздочкой. Канал события.
pub fn event_flow(source: &str, target: &str) -> String {
    match (source, target) {
        ("core", "webview") => String::from("Rust -> JS: emit"),
        ("webview", "core") => String::from("JS -> Rust: emit_to"),
        _ => String::from("направление не описано"),
    }
}

#[cfg(test)]
#[path = "../lesson_05_tests.rs"]
mod tests;
