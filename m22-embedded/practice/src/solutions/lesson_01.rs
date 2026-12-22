//! Эталонные решения задач урока 22.1. «Мир без операционной системы».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_01`.

/// Задача 1. Вердикт бюджета.
pub fn budget_verdict(
    flash_kb: u32,
    ram_kb: u32,
    firmware_kb: u32,
    globals_kb: u32,
) -> &'static str {
    if firmware_kb > flash_kb {
        return "не хватает flash";
    }
    if globals_kb > ram_kb {
        return "не хватает RAM";
    }
    "помещается"
}

/// Задача 2. Куда положить данные.
pub fn data_placement(size_bytes: usize) -> &'static str {
    if size_bytes <= 128 {
        "стек"
    } else {
        "статика или heapless"
    }
}

/// Задача 3. Роль инструмента.
pub fn ecosystem_role(kind: &str) -> &'static str {
    match kind {
        "hal" => "embedded-hal: типажи периферии",
        "rtic" => "RTIC: конкурентность на прерываниях",
        "embassy" => "Embassy: async-исполнитель",
        "defmt" => "defmt: компактный журнал",
        _ => "инструмент не описан",
    }
}

/// Задача 4. Носитель практики.
pub fn practice_medium(kind: &str) -> &'static str {
    match kind {
        "board" => "плата: настоящая периферия и отказы",
        "emulator" => "эмулятор: прошивка без железа",
        "pc" => "логика на ПК: cargo test без железа",
        _ => "неизвестный носитель",
    }
}

/// Задача 5 со звёздочкой. Карта периферии.
pub fn peripheral_map(entries: &[(&str, u32)]) -> String {
    entries
        .iter()
        .map(|(name, address)| format!("{name}@{address:#x}"))
        .collect::<Vec<String>>()
        .join(", ")
}

#[cfg(test)]
#[path = "../lesson_01_tests.rs"]
mod tests;
