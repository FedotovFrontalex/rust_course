//! Задачи урока 15.2. «CLI».
//!
//! Проверка из папки `practice`: `cargo test lesson_02`.
//!
//! Структуры задач уже выводят макросы `clap`, но у их полей не хватает
//! атрибутов: добавьте их и напишите функции. Задача 5 — со звёздочкой.

use std::io::{self, BufRead, Write};

use clap::{Parser, Subcommand};

/// Аргументы программы `greet` (задача 1).
#[derive(Parser)]
#[command(name = "greet")]
pub struct GreetArgs {
    /// Кого приветствовать.
    pub name: String,
    /// Писать заглавными буквами.
    pub shout: bool,
}

/// Задача 1. Приветствие: `привет, {name}!`, а с флагом — заглавными буквами.
#[allow(unused_variables)]
pub fn greeting(args: &GreetArgs) -> String {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Аргументы программы `repeat` (задача 2).
#[derive(Parser)]
#[command(name = "repeat")]
pub struct RepeatArgs {
    /// Что повторять.
    pub text: String,
    /// Сколько раз повторить.
    pub count: usize,
    /// Что поставить перед каждым повтором.
    pub prefix: Option<String>,
}

/// Задача 2. Повторяет `text` `count` раз, добавляя спереди `prefix`.
#[allow(unused_variables)]
pub fn lines(args: &RepeatArgs) -> Vec<String> {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Подкоманда программы `todo` (задача 3).
#[derive(Subcommand)]
pub enum TodoCommand {
    /// Добавить задачу.
    Add { text: String },
    /// Удалить задачу.
    Remove { text: String },
}

/// Аргументы программы `todo` (задача 3).
#[derive(Parser)]
#[command(name = "todo")]
pub struct TodoArgs {
    /// Оставить только текст задачи.
    pub quiet: bool,
    /// Что сделать.
    #[command(subcommand)]
    pub command: TodoCommand,
}

/// Задача 3. Описывает действие: `добавить: {text}`, `удалить: {text}` или только текст.
#[allow(unused_variables)]
pub fn describe(args: &TodoArgs) -> String {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Переводит каждую строку входа в верхний регистр и пишет её в выход.
#[allow(unused_variables)]
pub fn upper_lines(input: &mut dyn BufRead, output: &mut dyn Write) -> io::Result<()> {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Рисует полосу прогресса: `bar(5, 10, 10)` даёт `[#####-----] 50%`.
#[allow(unused_variables)]
pub fn bar(step: usize, total: usize, width: usize) -> String {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_02_tests.rs"]
mod tests;
