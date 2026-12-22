//! Эталонные решения задач урока 23.2. «Файлы и дескрипторы».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_02`.

/// Задача 1. Режимы OpenOptions.
pub fn open_mode(create: bool, truncate: bool, append: bool) -> &'static str {
    match (create, truncate, append) {
        (_, _, true) => "append",
        (_, true, _) => "truncate",
        (true, _, _) => "create",
        _ => "read",
    }
}

/// Задача 2. Атомарное создание.
pub fn create_result(exists: bool) -> &'static str {
    if exists {
        "уже существует"
    } else {
        "файл создан"
    }
}

/// Задача 3. Права в восьмеричной записи.
pub fn mode_describes(mode: u32) -> &'static str {
    match mode {
        0o600 => "только владелец",
        0o644 => "владелец пишет, все читают",
        0o777 => "все могут всё: пересмотреть",
        _ => "нестандартный режим",
    }
}

/// Задача 4. Путь обхода.
pub fn walk_depth_limit(max_depth: u32, actual_depth: u32) -> &'static str {
    if actual_depth <= max_depth {
        "входит"
    } else {
        "пропущено"
    }
}

/// Задача 5 со звёздочкой. События наблюдателя.
pub fn event_summary(events: &[&str]) -> String {
    let created = events.iter().filter(|event| **event == "create").count();
    let modified = events.iter().filter(|event| **event == "modify").count();
    format!("создано: {created}, изменено: {modified}")
}

#[cfg(test)]
#[path = "../lesson_02_tests.rs"]
mod tests;
