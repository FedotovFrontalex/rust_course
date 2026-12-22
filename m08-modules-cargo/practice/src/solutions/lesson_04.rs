//! Эталонные решения задач урока 8.4.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_04`.

/// Правда ли, что `actual` не ниже `required`.
fn at_least(actual: (u32, u32, u32), required: (u32, u32, u32)) -> bool {
    if actual.0 != required.0 {
        actual.0 > required.0
    } else if actual.1 != required.1 {
        actual.1 > required.1
    } else {
        actual.2 >= required.2
    }
}

/// Задача 1.
pub fn parse_version(text: &str) -> Option<(u32, u32, u32)> {
    let mut numbers = Vec::new();
    for part in text.split('.') {
        numbers.push(part.parse::<u32>().ok()?);
    }
    if numbers.len() == 3 {
        Some((numbers[0], numbers[1], numbers[2]))
    } else {
        None
    }
}

/// Задача 2.
pub fn allows(required: (u32, u32, u32), actual: (u32, u32, u32)) -> bool {
    if !at_least(actual, required) {
        return false;
    }
    let (major, minor, patch) = required;
    if major != 0 {
        actual.0 == major
    } else if minor != 0 {
        actual.1 == minor
    } else {
        actual.2 == patch
    }
}

/// Задача 3.
pub fn bump_kind(old: (u32, u32, u32), new: (u32, u32, u32)) -> &'static str {
    if old.0 != new.0 {
        "мажорная"
    } else if old.1 != new.1 {
        "минорная"
    } else if old.2 != new.2 {
        "патч"
    } else {
        "без изменений"
    }
}

/// Задача 4.
pub fn dependency_kind(section: &str) -> &'static str {
    match section {
        "[dependencies]" => "везде",
        "[dev-dependencies]" => "тесты и примеры",
        "[build-dependencies]" => "сборочные скрипты",
        _ => "не зависимость",
    }
}

/// Задача 5 со звёздочкой.
pub fn lock_status(required: (u32, u32, u32), locked: (u32, u32, u32)) -> &'static str {
    if allows(required, locked) {
        "подходит"
    } else if at_least(required, locked) {
        "нужен cargo update"
    } else {
        "поменяйте требование"
    }
}

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;
