//! Эталонные решения задач урока 8.6.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_06`.

/// Сведения о крейте, которые видит посетитель crates.io.
pub struct CrateInfo {
    pub name: String,
    pub downloads: u32,
    pub days_since_release: u32,
    pub open_issues: u32,
    pub closed_issues: u32,
    pub has_docs: bool,
    pub has_repo: bool,
    pub dependencies: u32,
}

/// Задача 1.
pub fn is_mature(info: &CrateInfo) -> bool {
    info.has_docs && info.has_repo && info.days_since_release <= 365 && info.downloads >= 1_000
}

/// Задача 2.
pub fn open_share(info: &CrateInfo) -> Option<f64> {
    let total = info.open_issues + info.closed_issues;
    if total == 0 {
        None
    } else {
        Some(info.open_issues as f64 / total as f64)
    }
}

/// Задача 3.
pub fn risk_flags(info: &CrateInfo) -> Vec<&'static str> {
    let mut flags = Vec::new();
    if !info.has_docs {
        flags.push("нет документации");
    }
    if !info.has_repo {
        flags.push("нет репозитория");
    }
    if info.days_since_release > 365 {
        flags.push("давно не обновлялся");
    }
    if info.dependencies > 20 {
        flags.push("много зависимостей");
    }
    if info.open_issues > info.closed_issues {
        flags.push("много открытых вопросов");
    }
    flags
}

/// Задача 4.
pub fn verdict(info: &CrateInfo) -> &'static str {
    match risk_flags(info).len() {
        0 => "подходит",
        1..=2 => "с осторожностью",
        _ => "ищите другой",
    }
}

/// Задача 5 со звёздочкой.
pub fn pick(infos: &[CrateInfo]) -> Option<&str> {
    if infos.is_empty() {
        return None;
    }
    let mut best = 0;
    for (index, info) in infos.iter().enumerate().skip(1) {
        if risk_flags(info).len() < risk_flags(&infos[best]).len() {
            best = index;
        }
    }
    Some(infos[best].name.as_str())
}

#[cfg(test)]
#[path = "../lesson_06_tests.rs"]
mod tests;
