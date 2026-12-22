//! Эталонные решения задач урока 19.5. «Кроссплатформенность».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_05`.

/// Задача 1. Семейство платформы.
pub fn os_family(target_os: &str) -> &'static str {
    match target_os {
        "windows" => "windows",
        "linux" | "macos" => "unix",
        _ => "неизвестное семейство",
    }
}

/// Задача 2. Разбор целевой тройки.
pub fn triple_summary(triple: &str) -> String {
    let parts: Vec<&str> = triple.split('-').collect();
    let env = if parts.len() == 4 { parts[3] } else { "нет" };
    format!("архитектура {}, ОС {}, среда {}", parts[0], parts[2], env)
}

/// Задача 3. Команда rustup.
pub fn rustup_command(target: &str) -> String {
    format!("rustup target add {target}")
}

/// Задача 4. Нужна ли кросс-сборка.
pub fn needs_cross(host: &str, target: &str) -> bool {
    host != target
}

/// Задача 5 со звёздочкой. Отчёт платформ.
pub fn platform_report(host: &str, targets: &[&str]) -> Vec<String> {
    targets
        .iter()
        .map(|target| {
            if needs_cross(host, target) {
                format!("кросс-сборка {target}")
            } else {
                format!("родная сборка {target}")
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "../lesson_05_tests.rs"]
mod tests;
