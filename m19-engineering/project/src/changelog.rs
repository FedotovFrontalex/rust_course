//! Запись в changelog по соглашению «Keep a Changelog» (урок 19.2).

/// Запись версии: заголовок `## [{version}] — {date}` и по строке на изменение.
pub fn changelog_entry(version: &str, date: &str, changes: &[&str]) -> String {
    let mut entry = format!("## [{version}] — {date}\n");
    for change in changes {
        entry.push_str("- ");
        entry.push_str(change);
        entry.push('\n');
    }
    entry
}
