//! Эталонные решения задач урока 19.1. «Совместимость и версии».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_01`.

/// Задача 1. Выбор номера версии.
pub fn bump_version(version: &str, breaking: bool, features: bool) -> String {
    let parts: Vec<u32> = version
        .split('.')
        .map(|part| part.parse().expect("номер версии"))
        .collect();
    if breaking {
        format!("{}.0.0", parts[0] + 1)
    } else if features {
        format!("{}.{}.0", parts[0], parts[1] + 1)
    } else {
        format!("{}.{}.{}", parts[0], parts[1], parts[2] + 1)
    }
}

/// Задача 2. Каретка и совместимость.
pub fn is_caret_compatible(requirement: &str, version: &str) -> bool {
    let req: Vec<u32> = requirement
        .split('.')
        .map(|part| part.parse().expect("номер версии"))
        .collect();
    let ver: Vec<u32> = version
        .split('.')
        .map(|part| part.parse().expect("номер версии"))
        .collect();
    let same_left = if req[0] != 0 {
        ver[0] == req[0]
    } else if req[1] != 0 {
        ver[0] == 0 && ver[1] == req[1]
    } else {
        ver == req
    };
    same_left && ver >= req
}

/// Задача 3. Отчёт о MSRV.
pub fn msrv_report(toolchain: u32, required: u32) -> &'static str {
    if toolchain >= required {
        "сборка разрешена"
    } else {
        "cargo откажет: обновите тулчейн"
    }
}

/// Задача 4. Сообщение об устаревании.
pub fn deprecation_note(since: &str, instead: &str) -> String {
    format!("устарело с {since}: используйте {instead}")
}

/// Задача 5 со звёздочкой. Нарушения SemVer.
pub fn semver_violations(old: &[&str], new: &[&str]) -> Vec<String> {
    old.iter()
        .filter(|item| !new.contains(item))
        .map(|item| {
            let start = item.find("fn ").expect("элемент с fn ") + 3;
            let end = item[start..].find('(').expect("имя со скобкой") + start;
            String::from(&item[start..end])
        })
        .collect()
}

#[cfg(test)]
#[path = "../lesson_01_tests.rs"]
mod tests;
