//! Эталонные решения практических задач экзамена Модуля 26.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.

/// Задача 1. План диплома.
pub fn capstone_plan() -> Vec<&'static str> {
    vec![
        "проектирование: тема, требования, ADR",
        "разработка: каркас, логика, интеграция",
        "выпуск: гейт, документация, тег",
        "защита: демо, архитектура, вопросы",
    ]
}

/// Задача 2. Гейт диплома.
pub fn capstone_gate(tests: bool, docs: bool, adr: bool, demo: bool) -> Vec<String> {
    let mut problems = Vec::new();
    if !tests {
        problems.push("тесты".to_string());
    }
    if !docs {
        problems.push("документация".to_string());
    }
    if !adr {
        problems.push("ADR".to_string());
    }
    if !demo {
        problems.push("демонстрация".to_string());
    }
    if problems.is_empty() {
        vec!["диплом готов".to_string()]
    } else {
        problems
    }
}

/// Задача 3. Отчёт защиты.
pub fn defense_report(question: &str, adr: u32) -> String {
    format!("{question}: см. ADR-{adr:04}")
}

/// Задача 4 со звёздочкой. Приёмка диплома.
pub fn capstone_score(
    design: bool,
    development: bool,
    release: bool,
    defense: bool,
) -> &'static str {
    let passed = [design, development, release, defense].iter().filter(|ok| **ok).count();
    match passed {
        4 => "диплом сдан",
        3 => "почти готов",
        _ => "продолжайте работу",
    }
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
