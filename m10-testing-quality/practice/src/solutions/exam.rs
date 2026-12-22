//! Эталонные решения экзамена по модулю 10.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.

#[cfg(test)]
use mockall::automock;
use std::fs;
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

/// Задача 1. Один проход со счётчиком глубины.
pub fn is_balanced(text: &str) -> bool {
    let mut depth = 0_i64;
    for character in text.chars() {
        match character {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            _ => return false,
        }
    }
    depth == 0
}

/// Бухгалтерия для задачи 2.
#[cfg_attr(test, automock)]
pub trait Ledger {
    /// Списывает сумму со счёта; `Err` — с причиной отказа.
    fn withdraw(&mut self, account: u32, amount: u32) -> Result<(), String>;

    /// Зачисляет сумму на счёт.
    fn deposit(&mut self, account: u32, amount: u32);
}

/// Задача 2. Знак вопроса возвращает причину отказа до зачисления.
pub fn transfer(ledger: &mut dyn Ledger, from: u32, to: u32, amount: u32) -> Result<(), String> {
    ledger.withdraw(from, amount)?;
    ledger.deposit(to, amount);
    Ok(())
}

/// Задача 3. По одному числу в строке.
pub fn save_report(dir: &Path, name: &str, rows: &[u32]) -> std::io::Result<PathBuf> {
    let path = dir.join(name);
    let mut text = String::new();
    for row in rows {
        text.push_str(&row.to_string());
        text.push('\n');
    }
    fs::write(&path, text)?;
    Ok(path)
}

/// Задача 3. Ошибка разбора превращается в ошибку ввода-вывода,
/// чтобы функция укладывалась в один тип результата.
pub fn read_report(path: &Path) -> std::io::Result<Vec<u32>> {
    let text = fs::read_to_string(path)?;
    text.lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            line.parse()
                .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))
        })
        .collect()
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
