//! Эталонные решения задач урока 20.5. «Границы крейтов».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_05`.

/// Задача 1. Члены workspace.
pub fn member_count(members: &[&str]) -> usize {
    members.len()
}

/// Задача 2. Строка опциональной зависимости.
pub fn optional_dep(name: &str, version: &str) -> String {
    format!("{name} = {{ version = \"{version}\", optional = true }}")
}

/// Задача 3. Строка default-фич.
pub fn default_feature_line(features: &[&str]) -> String {
    if features.is_empty() {
        return String::from("default = []");
    }
    let quoted: Vec<String> = features
        .iter()
        .map(|feature| format!("\"{feature}\""))
        .collect();
    format!("default = [{}]", quoted.join(", "))
}

/// Задача 4. Видимость элемента.
pub fn visibility_check(item_path: &str) -> &'static str {
    if item_path.starts_with("pub(crate)") {
        "внутренний: версия не обещает"
    } else if item_path.starts_with("pub") {
        "публичный API: часть контракта версии"
    } else if item_path.starts_with("fn") {
        "приватный: только модуль"
    } else {
        "неизвестный модификатор"
    }
}

/// Задача 5 со звёздочкой. Унификация фич.
pub fn affected_crates(target: &str, table: &[(&str, &[&str])]) -> Vec<String> {
    let mut result = Vec::new();
    for (name, features) in table {
        if (features.contains(&target) || *name == target)
            && !result.iter().any(|found| found == name)
        {
            result.push(String::from(*name));
        }
    }
    result
}

#[cfg(test)]
#[path = "../lesson_05_tests.rs"]
mod tests;
