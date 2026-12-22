//! Эталонные решения задач урока 19.6. «Контейнеры и деплой».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_06`.

/// Задача 1. Число этапов сборки.
pub fn dockerfile_stages(lines: &[&str]) -> usize {
    lines.iter().filter(|line| line.starts_with("FROM ")).count()
}

/// Задача 2. Флаг проброса порта.
pub fn port_flag(inner: u16, outer: u16) -> String {
    format!("-p {outer}:{inner}")
}

/// Задача 3. Последовательность остановки.
pub fn stop_sequence(timeout_secs: u32) -> String {
    format!("SIGTERM, ожидание {timeout_secs} с, SIGKILL")
}

/// Задача 4. Статический бинарник.
pub fn is_static(ldd_line: &str) -> bool {
    ldd_line.contains("not a dynamic executable")
}

/// Задача 5 со звёздочкой. Слои образа.
pub fn layer_count(instructions: &[&str]) -> usize {
    instructions
        .iter()
        .filter(|line| {
            line.starts_with("RUN ") || line.starts_with("COPY ") || line.starts_with("ADD ")
        })
        .count()
}

#[cfg(test)]
#[path = "../lesson_06_tests.rs"]
mod tests;
