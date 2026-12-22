//! Эталонные решения задач урока 19.3. «Безопасность зависимостей».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_03`.

use std::collections::{HashMap, HashSet};

/// Задача 1. Категория severity.
pub fn severity_level(score: u8) -> &'static str {
    match score {
        0..=3 => "низкая",
        4..=6 => "средняя",
        7..=8 => "высокая",
        9..=10 => "критическая",
        _ => "неизвестный балл",
    }
}

/// Задача 2. Вердикт аудита.
pub fn audit_verdict(vulnerabilities: u32, warnings: u32) -> &'static str {
    if vulnerabilities > 0 {
        "исправьте уязвимости перед релизом"
    } else if warnings > 0 {
        "предупреждения RUSTSEC посмотрите перед релизом"
    } else {
        "чисто"
    }
}

/// Задача 3. Белый список лицензий.
pub fn license_allowed(license: &str) -> bool {
    matches!(
        license,
        "MIT" | "Apache-2.0" | "BSD-3-Clause" | "ISC" | "Unicode-3.0"
    )
}

/// Задача 4. Описание проверки cargo-deny.
pub fn deny_section(kind: &str) -> &'static str {
    match kind {
        "advisories" => "записи RUSTSEC для версий из lock-файла",
        "bans" => "запрещённые крейты и дубликаты версий",
        "licenses" => "лицензии вне белого списка",
        "sources" => "источники вне разрешённых",
        _ => "неизвестная проверка",
    }
}

/// Задача 5 со звёздочкой. Дубликаты версий.
pub fn duplicate_versions(deps: &[&str]) -> Vec<String> {
    let mut seen: HashMap<&str, HashSet<&str>> = HashMap::new();
    for dep in deps {
        let (name, version) = dep.split_once(' ').expect("имя и версия через пробел");
        seen.entry(name).or_default().insert(version);
    }
    let mut result = Vec::new();
    for dep in deps {
        let (name, _) = dep.split_once(' ').expect("имя и версия через пробел");
        if seen[name].len() > 1 && !result.iter().any(|found| found == name) {
            result.push(String::from(name));
        }
    }
    result
}

#[cfg(test)]
#[path = "../lesson_03_tests.rs"]
mod tests;
