//! Эталонные решения задач урока 8.3.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_03`.

/// Значение строки вида `name = "tools"`: текст без кавычек.
fn setting(line: &str) -> Option<String> {
    let (_, value) = line.split_once('=')?;
    Some(value.trim().replace('"', ""))
}

/// Имя пакета из раздела `[package]`.
fn package_name(manifest: &str) -> Option<String> {
    let mut in_package = false;
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_package = line == "[package]";
        } else if in_package && line.starts_with("name") {
            return setting(line);
        }
    }
    None
}

/// Задача 1.
pub fn crate_name(package: &str) -> String {
    package.trim().replace('-', "_")
}

/// Задача 2.
pub fn target_kind(path: &str) -> &'static str {
    if path == "src/lib.rs" {
        "библиотека"
    } else if path == "src/main.rs" || path.starts_with("src/bin/") {
        "программа"
    } else if path.starts_with("tests/") {
        "интеграционные тесты"
    } else if path.starts_with("examples/") {
        "пример"
    } else {
        "не цель"
    }
}

/// Задача 3.
pub fn bin_names(manifest: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut in_bin = false;
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_bin = line == "[[bin]]";
        } else if in_bin && line.starts_with("name") {
            if let Some(name) = setting(line) {
                names.push(name);
            }
        }
    }
    names
}

/// Задача 4.
pub fn default_binary(manifest: &str) -> Option<String> {
    let mut in_package = false;
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_package = line == "[package]";
        } else if in_package && line.starts_with("default-run") {
            return setting(line);
        }
    }
    None
}

/// Задача 5 со звёздочкой.
pub fn entry_points(manifest: &str, has_main: bool) -> Vec<String> {
    let mut names = Vec::new();
    if has_main {
        let main = package_name(manifest);
        if let Some(package) = main {
            names.push(crate_name(&package));
        }
    }
    for name in bin_names(manifest) {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

#[cfg(test)]
#[path = "../lesson_03_tests.rs"]
mod tests;
