//! Эталонные решения задач урока 24.6. «Интеграция с ОС».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_06`.

/// Задача 1. Инструмент интеграции.
pub fn os_tool(task: &str) -> &'static str {
    match task {
        "file" => "rfd: диалоги выбора файлов",
        "clipboard" => "arboard: системный буфер",
        "tray" => "системный трей: иконка и меню",
        "a11y" => "accesskit: доступность",
        _ => "инструмент не описан",
    }
}

/// Задача 2. Результат диалога.
pub fn dialog_result(path: Option<&str>) -> String {
    match path {
        Some(path) => format!("выбран: {path}"),
        None => String::from("отменено"),
    }
}

/// Задача 3. Фильтр диалога.
pub fn filter_accepted(extension: &str, allowed: &[&str]) -> bool {
    allowed.contains(&extension)
}

/// Задача 4. Слой интеграции.
pub fn layer_of(kind: &str) -> &'static str {
    if matches!(kind, "clipboard" | "file_dialog" | "tray") {
        "интеграция с ОС"
    } else if matches!(kind, "logic" | "validation") {
        "логика приложения"
    } else {
        "слой не определён"
    }
}

/// Задача 5 со звёздочкой. Доступность метки.
pub fn accessibility_ok(label: &str) -> bool {
    !label.trim().is_empty()
}

#[cfg(test)]
#[path = "../lesson_06_tests.rs"]
mod tests;
