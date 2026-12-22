//! Эталонные решения задач урока 19.7. «Отладка и ревью».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_07`.

use std::collections::HashSet;

/// Задача 1. Уровень трассировки.
pub fn backtrace_level(env_value: &str) -> &'static str {
    match env_value {
        "" | "0" => "без трассировки",
        "1" => "краткая трассировка",
        "full" => "полная трассировка",
        _ => "неизвестное значение",
    }
}

/// Задача 2. Инструмент отладки.
pub fn debug_tool(kind: &str) -> &'static str {
    match kind {
        "dbg" => "быстрый след: dbg! печатает файл, строку и значение",
        "log" => "журнал по уровням: trace! и debug! не шумят в продакшене",
        "gdb" => "rust-gdb: обёртка gdb с точками останова",
        "lldb" => "rust-lldb: обёртка lldb",
        _ => "неизвестный инструмент",
    }
}

/// Задача 3. Вопрос ревью по пункту.
pub fn review_question(item: &str) -> &'static str {
    match item {
        "тесты" => "ключевое поведение покрыто тестами?",
        "ошибки" => "ошибки обрабатываются, а не unwrap?",
        "безопасность" => "внешние данные проверены перед использованием?",
        "api" => "имена и сигнатуры понятны без чтения тела?",
        _ => "пункт не из чек-листа",
    }
}

/// Задача 4. Оценка размера PR.
pub fn pr_size(lines: u32) -> &'static str {
    match lines {
        0..=100 => "компактный PR",
        101..=400 => "нормальный",
        401..=1000 => "большой: дробить",
        _ => "огромный: обязательно дробить",
    }
}

/// Задача 5 со звёздочкой. Файлы из трассировки.
pub fn backtrace_files(lines: &[&str]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    for line in lines {
        let Some(rest) = line.strip_prefix("at ") else {
            continue;
        };
        let (file, _) = rest.split_once(':').expect("кадр с файлом:строка");
        if seen.insert(file) {
            result.push(String::from(file));
        }
    }
    result
}

#[cfg(test)]
#[path = "../lesson_07_tests.rs"]
mod tests;
