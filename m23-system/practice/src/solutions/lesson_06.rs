//! Эталонные решения задач урока 23.6. «Время и сведения о системе».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_06`.

/// Задача 1. Часы для задачи.
pub fn clock_for(task: &str) -> &'static str {
    match task {
        "duration" => "Instant: монотонные",
        "timestamp" => "SystemTime: настенные",
        "journal date" => "SystemTime + time",
        _ => "часы не подобраны",
    }
}

/// Задача 2. Переменная с умолчанием.
pub fn env_or(value: Option<String>, default: &str) -> String {
    value.unwrap_or_else(|| String::from(default))
}

/// Задача 3. Порт из переменной.
pub fn parse_port(value: Option<&str>) -> u16 {
    value
        .and_then(|text| text.parse().ok())
        .unwrap_or(8080)
}

/// Задача 4. Дельта снимков.
pub fn cpu_delta(first: u32, second: u32) -> u32 {
    second.saturating_sub(first)
}

/// Задача 5 со звёздочкой. Отчёт памяти.
pub fn memory_report(total_kb: u32, used_kb: u32) -> String {
    if total_kb == 0 {
        return String::from("нет данных");
    }
    let percent = used_kb * 100 / total_kb;
    format!("память: {used_kb}/{total_kb} КБ ({percent}%)")
}

#[cfg(test)]
#[path = "../lesson_06_tests.rs"]
mod tests;
