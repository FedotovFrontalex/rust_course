//! Эталонные решения задач урока 19.2. «Публикация крейта».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_02`.

/// Задача 1. Имя пакета.
pub fn package_filename(name: &str, version: &str) -> String {
    format!("{name}-{version}.crate")
}

/// Задача 2. Готовность манифеста.
pub fn metadata_complete(has_description: bool, has_license: bool) -> &'static str {
    match (has_description, has_license) {
        (true, true) => "можно публиковать",
        (false, false) => "добавьте description и license",
        (false, true) => "добавьте description",
        (true, false) => "добавьте license",
    }
}

/// Задача 3. Запись в changelog.
pub fn changelog_entry(version: &str, date: &str, changes: &[&str]) -> String {
    let mut entry = format!("## [{version}] — {date}\n");
    for change in changes {
        entry.push_str("- ");
        entry.push_str(change);
        entry.push('\n');
    }
    entry
}

/// Задача 4. Ссылка на документацию.
pub fn docs_link(name: &str, version: &str) -> String {
    format!("https://docs.rs/{name}/{version}")
}

/// Задача 5 со звёздочкой. Проблемы пакета.
pub fn package_issues(files: &[&str], size_kb: u64, limit_kb: u64) -> Vec<String> {
    let mut issues = Vec::new();
    if size_kb > limit_kb {
        issues.push(format!(
            "размер {size_kb} KB превышает лимит {limit_kb} KB"
        ));
    }
    for file in files {
        if file.ends_with(".env") || file.contains("secret") {
            issues.push(format!("лишний файл {file}"));
        }
    }
    issues
}

#[cfg(test)]
#[path = "../lesson_02_tests.rs"]
mod tests;
