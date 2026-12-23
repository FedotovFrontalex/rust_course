//! Эталонные решения задач урока 15.2. «CLI».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_02`.

use std::io::{self, BufRead, Write};

use clap::{Parser, Subcommand};

/// Аргументы программы `greet` (задача 1).
#[derive(Parser)]
#[command(name = "greet")]
pub struct GreetArgs {
    /// Кого приветствовать.
    pub name: String,
    /// Писать заглавными буквами.
    #[arg(short, long)]
    pub shout: bool,
}

/// Задача 1. Приветствие: `привет, {name}!`, а с флагом — заглавными буквами.
pub fn greeting(args: &GreetArgs) -> String {
    let greeting = format!("привет, {}!", args.name);
    if args.shout {
        greeting.to_uppercase()
    } else {
        greeting
    }
}

/// Аргументы программы `repeat` (задача 2).
#[derive(Parser)]
#[command(name = "repeat")]
pub struct RepeatArgs {
    /// Что повторять.
    pub text: String,
    /// Сколько раз повторить.
    #[arg(short, long, default_value_t = 1)]
    pub count: usize,
    /// Что поставить перед каждым повтором.
    #[arg(short, long)]
    pub prefix: Option<String>,
}

/// Задача 2. Повторяет `text` `count` раз, добавляя спереди `prefix`.
pub fn lines(args: &RepeatArgs) -> Vec<String> {
    let prefix = args.prefix.as_deref().unwrap_or("");
    let mut lines = Vec::new();
    for _ in 0..args.count {
        lines.push(format!("{}{}", prefix, args.text));
    }
    lines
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
    #[arg(short, long)]
    pub quiet: bool,
    /// Что сделать.
    #[command(subcommand)]
    pub command: TodoCommand,
}

/// Задача 3. Описывает действие: `добавить: {text}`, `удалить: {text}` или только текст.
pub fn describe(args: &TodoArgs) -> String {
    let text = match &args.command {
        TodoCommand::Add { text } | TodoCommand::Remove { text } => text,
    };
    if args.quiet {
        return text.clone();
    }
    let verb = match &args.command {
        TodoCommand::Add { .. } => "добавить",
        TodoCommand::Remove { .. } => "удалить",
    };
    format!("{verb}: {text}")
}

/// Задача 4. Переводит каждую строку входа в верхний регистр и пишет её в выход.
pub fn upper_lines(input: &mut dyn BufRead, output: &mut dyn Write) -> io::Result<()> {
    for line in input.lines() {
        writeln!(output, "{}", line?.to_uppercase())?;
    }
    output.flush()
}

/// Задача 5 со звёздочкой. Рисует полосу прогресса: `bar(5, 10, 10)` даёт `[#####-----] 50%`.
pub fn bar(step: usize, total: usize, width: usize) -> String {
    let (filled, percent) = if total == 0 {
        (0, 0)
    } else {
        (
            (width * step / total).min(width),
            (step * 100 / total).min(100),
        )
    };
    let done = "#".repeat(filled);
    let left = "-".repeat(width - filled);
    format!("[{done}{left}] {percent}%")
}

#[cfg(test)]
#[path = "../lesson_02_tests.rs"]
mod tests;
