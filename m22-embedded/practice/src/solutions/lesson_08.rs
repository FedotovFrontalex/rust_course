//! Эталонные решения задач урока 22.8. «Отладка и надёжность».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_08`.

/// Задача 1. Инструмент по назначению.
pub fn debug_tool(kind: &str) -> &'static str {
    match kind {
        "flash" => "cargo flash: сборка и загрузка",
        "debugger" => "точки останова в редакторе через probe-rs",
        "rtt" => "журнал defmt в реальном времени",
        _ => "инструмент не описан",
    }
}

/// Задача 2. Кормление сторожа.
pub fn watchdog_ok(gaps_ms: &[u32], timeout_ms: u32) -> bool {
    gaps_ms.iter().all(|gap| *gap <= timeout_ms)
}

/// Задача 3. Вердикт размера прошивки.
pub fn firmware_verdict(total_kb: u32, limit_kb: u32) -> String {
    if total_kb <= limit_kb {
        format!("в лимите: {total_kb} КБ")
    } else {
        format!("превышение: {} КБ", total_kb - limit_kb)
    }
}

/// Задача 4. Слой теста.
pub fn test_layer(layer: &str) -> &'static str {
    match layer {
        "logic" => "конечный автомат: cargo test",
        "mock" => "embedded-hal-mock: драйвер против заглушек шины",
        "hardware" => "плата: вручную, настоящие отказы",
        _ => "слои не описаны",
    }
}

/// Задача 5 со звёздочкой. Пропущенные кормления.
pub fn missed_feeds(gaps_ms: &[u32], timeout_ms: u32) -> u32 {
    gaps_ms
        .iter()
        .filter(|gap| **gap > timeout_ms)
        .count() as u32
}

#[cfg(test)]
#[path = "../lesson_08_tests.rs"]
mod tests;
