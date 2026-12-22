//! Эталонные решения задач урока 10.7.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_07`.

use std::cell::Cell;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::OnceLock;
use tempfile::TempDir;

/// Задача 1. Каждая строка заканчивается переводом; пустой список — пустая строка.
pub fn config_text(sections: usize, port: u32) -> String {
    let mut text = String::new();
    for index in 0..sections {
        text.push_str(&format!("[section{index}]\nport = {port}\n"));
    }
    text
}

/// Задача 2. Папка возвращается наружу: пока она жива, жив и файл.
pub fn temp_file(name: &str, text: &str) -> std::io::Result<(TempDir, PathBuf)> {
    let dir = TempDir::new()?;
    let path = dir.path().join(name);
    std::fs::write(&path, text)?;
    Ok((dir, path))
}

/// Задача 3. Статическое значение живёт всё время работы программы,
/// поэтому ссылка на него тоже.
pub fn shared_dictionary() -> &'static BTreeSet<String> {
    static WORDS: OnceLock<BTreeSet<String>> = OnceLock::new();
    WORDS.get_or_init(|| {
        ["кот", "пёс", "бык"]
            .into_iter()
            .map(String::from)
            .collect()
    })
}

/// Задача 4. Запоминает прежнее значение ячейки и возвращает его
/// при выходе из области видимости.
pub struct Restore<'a> {
    cell: &'a Cell<i32>,
    previous: i32,
}

impl<'a> Restore<'a> {
    /// Запоминает текущее значение ячейки.
    pub fn new(cell: &'a Cell<i32>) -> Self {
        Restore {
            cell,
            previous: cell.get(),
        }
    }
}

impl Drop for Restore<'_> {
    fn drop(&mut self) {
        self.cell.set(self.previous);
    }
}

/// Задача 5 со звёздочкой. Рабочая папка теста: файлы создаются разом
/// и исчезают вместе с ней.
pub struct Workspace {
    dir: TempDir,
}

impl Workspace {
    /// Создаёт папку и записывает в неё перечисленные файлы.
    pub fn new(files: &[(&str, &str)]) -> std::io::Result<Self> {
        let workspace = Workspace {
            dir: TempDir::new()?,
        };
        for (name, text) in files.iter().copied() {
            std::fs::write(workspace.dir.path().join(name), text)?;
        }
        Ok(workspace)
    }

    /// Путь к файлу `name` внутри рабочей папки.
    pub fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    /// Читает файл `name` внутри рабочей папки.
    pub fn read(&self, name: &str) -> std::io::Result<String> {
        std::fs::read_to_string(self.path(name))
    }
}

#[cfg(test)]
#[path = "../lesson_07_tests.rs"]
mod tests;
