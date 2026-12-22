//! Задачи урока 8.3. Пакеты и крейты.
//!
//! Проверка из папки `practice`: `cargo test lesson_03`.

/// Значение строки вида `name = "tools"`: текст без кавычек.
#[allow(dead_code)]
fn setting(line: &str) -> Option<String> {
    let (_, value) = line.split_once('=')?;
    Some(value.trim().replace('"', ""))
}

/// Имя пакета из раздела `[package]`.
#[allow(dead_code)]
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

/// Задача 1. Имя крейта по имени пакета: дефисы становятся подчёркиваниями.
///
/// Пример: `log-analyzer` даёт `log_analyzer`.
#[allow(unused_variables)]
pub fn crate_name(package: &str) -> String {
    // TODO: решите задачу
    todo!()
}

/// Задача 2. Вид цели по пути файла: библиотека, программа,
/// интеграционные тесты, пример или не цель.
///
/// Пример: `src/lib.rs` — библиотека, `src/bin/count.rs` — программа,
/// `notes.txt` — не цель.
#[allow(unused_variables)]
pub fn target_kind(path: &str) -> &'static str {
    // TODO: решите задачу
    todo!()
}

/// Задача 3. Имена программ из разделов `[[bin]]` — в порядке появления.
///
/// Пример: манифест с разделами `convert` и `check` даёт два имени.
#[allow(unused_variables)]
pub fn bin_names(manifest: &str) -> Vec<String> {
    // TODO: решите задачу
    todo!()
}

/// Задача 4. Программа по умолчанию из `default-run`; нет строки — `None`.
///
/// Пример: `default-run = "convert"` даёт `Some` со значением `convert`.
#[allow(unused_variables)]
pub fn default_binary(manifest: &str) -> Option<String> {
    // TODO: решите задачу
    todo!()
}

/// Задача 5 со звёздочкой. Точки входа пакета: основной бинарник с именем
/// крейта, если есть `src/main.rs`, затем программы из `[[bin]]` без повторов.
///
/// Пример: пакет `tools` с программами `convert` и `check` даёт
/// `tools`, `convert`, `check`.
#[allow(unused_variables)]
pub fn entry_points(manifest: &str, has_main: bool) -> Vec<String> {
    // TODO: решите задачу
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_03_tests.rs"]
mod tests;
