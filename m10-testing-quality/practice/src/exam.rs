//! Экзамен по модулю 10: три практические задачи.
//!
//! Проверка из папки `practice`: `cargo test exam`.

#[cfg(test)]
use mockall::automock;
use std::path::{Path, PathBuf};

/// Эталон к задаче 1: убирает пары «()», пока находится хоть одна.
pub fn is_balanced_naive(text: &str) -> bool {
    let mut rest = String::from(text);
    loop {
        let shorter = rest.replace("()", "");
        if shorter == rest {
            break;
        }
        rest = shorter;
    }
    rest.is_empty()
}

/// Задача 1. Скобки сбалансированы, если каждой закрывающей соответствует
/// предшествующая открывающая. Любой другой символ делает текст неверным.
///
/// Примеры: `""` и `"(()())"` — верные, `")("`, `"(()"`, `"(a)"` — нет.
#[allow(unused_variables)]
pub fn is_balanced(text: &str) -> bool {
    // TODO: решите задачу 1
    todo!()
}

/// Бухгалтерия для задачи 2.
#[cfg_attr(test, automock)]
pub trait Ledger {
    /// Списывает сумму со счёта; `Err` — с причиной отказа.
    fn withdraw(&mut self, account: u32, amount: u32) -> Result<(), String>;

    /// Зачисляет сумму на счёт.
    fn deposit(&mut self, account: u32, amount: u32);
}

/// Задача 2. Переводит сумму со счёта `from` на счёт `to`: сначала списание,
/// затем зачисление. При отказе списания возвращает его причину и ничего
/// не зачисляет.
#[allow(unused_variables)]
pub fn transfer(ledger: &mut dyn Ledger, from: u32, to: u32, amount: u32) -> Result<(), String> {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. Записывает числа отчёта в файл `name` внутри папки `dir` —
/// по одному в строке — и возвращает путь к файлу.
#[allow(unused_variables)]
pub fn save_report(dir: &Path, name: &str, rows: &[u32]) -> std::io::Result<PathBuf> {
    // TODO: решите задачу 3
    todo!()
}

/// Задача 3. Читает отчёт, записанный `save_report`.
#[allow(unused_variables)]
pub fn read_report(path: &Path) -> std::io::Result<Vec<u32>> {
    // TODO: решите задачу 3
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
