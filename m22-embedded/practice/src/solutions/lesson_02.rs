//! Эталонные решения задач урока 22.2. «`no_std`».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_02`.

/// Задача 1. Слой библиотеки.
pub fn std_layers(part: &str) -> &'static str {
    match part {
        "core" => "язык и примитивы: есть всегда",
        "alloc" => "коллекции: нужен аллокатор",
        "std" => "ОС: файлы, сеть, потоки",
        _ => "слой не описан",
    }
}

/// Задача 2. Есть ли без операционной системы.
pub fn has_without_os(kind: &str) -> bool {
    matches!(kind, "Option" | "Result" | "slice")
}

/// Задача 3. Роль обработчика паники.
pub fn panic_handler_role(kind: &str) -> &'static str {
    match kind {
        "required" => "обязателен: без него no_std не соберётся",
        "halt" => "типовой: вечный цикл",
        "log" => "журнал defmt, затем остановка",
        _ => "роль не описана",
    }
}

/// Задача 4. Точка входа.
pub fn entry_point(kind: &str) -> &'static str {
    match kind {
        "std_main" => "fn main: зовёт ОС",
        "no_main" => "#![no_main]: точку даёт cortex-m-rt",
        "reset" => "Reset handler: стартовый код платформы",
        _ => "не описано",
    }
}

/// Задача 5 со звёздочкой. Карта memory.x.
pub fn memory_x_summary(lines: &[&str]) -> String {
    let parts: Vec<String> = lines
        .iter()
        .filter_map(|line| {
            let (name, rest) = line.split_once(':')?;
            let address = rest.strip_prefix(" ORIGIN = ")?;
            Some(format!("{}@{}", name.trim(), address))
        })
        .collect();
    parts.join(", ")
}

#[cfg(test)]
#[path = "../lesson_02_tests.rs"]
mod tests;
