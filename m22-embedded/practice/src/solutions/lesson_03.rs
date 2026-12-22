//! Эталонные решения задач урока 22.3. «Первый запуск».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_03`.

/// Задача 1. Ритм мигалки.
pub fn blink_pattern(cycles: u32) -> Vec<&'static str> {
    (0..cycles)
        .map(|index| {
            if index % 2 == 0 {
                "on"
            } else {
                "off"
            }
        })
        .collect()
}

/// Задача 2. Цель по чипу.
pub fn flash_target(chip: &str) -> &'static str {
    match chip {
        "rp2040" => "thumbv6m-none-eabi",
        "stm32f4" | "nrf52840" => "thumbv7em-none-eabihf",
        _ => "неизвестный чип",
    }
}

/// Задача 3. Команда прошивки.
pub fn flash_command(chip: &str) -> String {
    format!("cargo flash --chip {chip} --release")
}

/// Задача 4. Формат журнала.
pub fn defmt_vs_std(kind: &str) -> &'static str {
    match kind {
        "defmt" => "компактный: битовые форматы, меньше flash",
        "println" => "полный текст: не для прошивки",
        _ => "формат не описан",
    }
}

/// Задача 5 со звёздочкой. Скважность ШИМ.
pub fn duty_percent(hi_ms: u32, period_ms: u32) -> u32 {
    if period_ms == 0 {
        return 0;
    }
    hi_ms * 100 / period_ms
}

#[cfg(test)]
#[path = "../lesson_03_tests.rs"]
mod tests;
