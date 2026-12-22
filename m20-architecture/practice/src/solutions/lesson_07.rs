//! Эталонные решения задач урока 20.7. «Решения и компромиссы».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_07`.

/// Задача 1. Имя файла ADR.
pub fn adr_name(number: u32, slug: &str) -> String {
    format!("docs/adr/{number:04}-{slug}.md")
}

/// Задача 2. Этап чтения чужого кода.
pub fn reading_order(step: &str) -> &'static str {
    match step {
        "docs" => "документация и примеры",
        "tests" => "тесты показывают ожидаемое поведение",
        "entry" => "входные точки: публичные типы и main",
        "src" => "источники по ссылкам [src]",
        _ => "неизвестный этап",
    }
}

/// Задача 3. Отмена решения.
pub fn supersede(old: u32, new: u32) -> String {
    format!("ADR-{old:04} отменён ADR-{new:04}")
}

/// Задача 4. Готовность PR.
pub fn pr_readiness(title: &str, has_tests: bool) -> &'static str {
    if title.is_empty() {
        "опишите, что и зачем"
    } else if !has_tests {
        "добавьте тесты"
    } else {
        "PR готов к ревью"
    }
}

/// Задача 5 со звёздочкой. Заголовок ADR.
pub fn decision_record(number: u32, status: &str, title: &str) -> String {
    format!("# ADR-{number:04}: {title}\n\nСтатус: {status}\n")
}

#[cfg(test)]
#[path = "../lesson_07_tests.rs"]
mod tests;
