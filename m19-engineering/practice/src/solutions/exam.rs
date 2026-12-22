//! Эталонные решения практических задач экзамена Модуля 19.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.

/// Ошибка разбора номера версии (задача 1).
#[derive(Debug, PartialEq)]
pub enum VersionError {
    BadNumber,
}

/// Задача 1. Новая версия по последствиям изменения.
pub fn next_version(current: &str, breaking: bool, features: bool) -> Result<String, VersionError> {
    let parts: Vec<u32> = current
        .split('.')
        .map(|chunk| chunk.parse::<u32>().map_err(|_| VersionError::BadNumber))
        .collect::<Result<Vec<u32>, VersionError>>()?;
    if parts.len() != 3 {
        return Err(VersionError::BadNumber);
    }
    if breaking {
        Ok(format!("{}.0.0", parts[0] + 1))
    } else if features {
        Ok(format!("{}.{}.0", parts[0], parts[1] + 1))
    } else {
        Ok(format!("{}.{}.{}", parts[0], parts[1], parts[2] + 1))
    }
}

/// Задача 1. Тег релиза.
pub fn tag_for(version: &str) -> String {
    format!("v{version}")
}

/// Задача 2. Запись changelog.
pub fn changelog_entry(version: &str, date: &str, changes: &[&str]) -> String {
    let mut entry = format!("## [{version}] — {date}\n");
    for change in changes {
        entry.push_str("- ");
        entry.push_str(change);
        entry.push('\n');
    }
    entry
}

/// Задача 3. Имя артефакта.
pub fn release_asset_name(name: &str, version: &str, target: &str) -> String {
    format!("{name}-{version}-{target}.zip")
}

/// Задача 4. Остановка контейнера.
pub fn stop_sequence(timeout_secs: u32) -> String {
    format!("SIGTERM, ожидание {timeout_secs} с, SIGKILL")
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
