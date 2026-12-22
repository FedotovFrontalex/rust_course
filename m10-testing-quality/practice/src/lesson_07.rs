//! Задачи урока 10.7. Тесты в реальном проекте.
//!
//! Задачи — помощники для тестов: фикстура, временный файл, общее данное
//! и охрана. Проверка из папки `practice`: `cargo test lesson_07`.

use std::cell::Cell;
use std::collections::BTreeSet;
use std::path::PathBuf;
use tempfile::TempDir;

/// Задача 1. Текст настроек для тестов: секции `section0`, `section1` и так
/// далее, в каждой одна строка `port = <port>`.
///
/// Пример: `config_text(2, 8080)` даёт текст из четырёх строк.
#[allow(unused_variables)]
pub fn config_text(sections: usize, port: u32) -> String {
    // TODO: решите задачу 1
    todo!()
}

/// Задача 2. Создаёт временную папку с файлом `name` и возвращает
/// папку и путь к файлу.
#[allow(unused_variables)]
pub fn temp_file(name: &str, text: &str) -> std::io::Result<(TempDir, PathBuf)> {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. Набор из трёх слов — «кот», «пёс», «бык», — построенный
/// один раз за всё время работы тестов.
pub fn shared_dictionary() -> &'static BTreeSet<String> {
    // TODO: решите задачу 3
    todo!()
}

/// Задача 4. Запоминает прежнее значение ячейки и возвращает его
/// при выходе из области видимости.
pub struct Restore<'a> {
    cell: &'a Cell<i32>,
    #[allow(dead_code)]
    previous: i32,
}

// TODO: решите задачу 4 — напишите `Restore::new` и реализацию `Drop`

/// Задача 5 со звёздочкой. Рабочая папка теста: файлы создаются разом
/// и исчезают вместе с ней.
pub struct Workspace {
    dir: TempDir,
}

impl Workspace {
    /// Путь к файлу `name` внутри рабочей папки.
    pub fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    /// Читает файл `name` внутри рабочей папки.
    pub fn read(&self, name: &str) -> std::io::Result<String> {
        std::fs::read_to_string(self.path(name))
    }

    // TODO: решите задачу 5 — напишите `Workspace::new`
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_07_tests.rs"]
mod tests;
