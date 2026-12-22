//! Эталонные решения задач урока 7.6.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_06`.

use std::borrow::Cow;
use std::cell::{Cell, OnceCell};
use std::sync::LazyLock;

/// Задача 1.
#[derive(Default)]
pub struct Clicks {
    count: Cell<u32>,
}

impl Clicks {
    /// Задача 1.
    pub fn new() -> Self {
        Clicks {
            count: Cell::new(0),
        }
    }

    /// Задача 1.
    pub fn click(&self) {
        self.count.set(self.count.get() + 1);
    }

    /// Задача 1.
    pub fn total(&self) -> u32 {
        self.count.get()
    }

    /// Задача 1.
    pub fn reset(&self) -> u32 {
        self.count.take()
    }
}

/// Задача 2.
#[derive(Default)]
pub struct Limits {
    max: OnceCell<u32>,
}

impl Limits {
    /// Задача 2.
    pub fn new() -> Self {
        Limits {
            max: OnceCell::new(),
        }
    }

    /// Задача 2.
    pub fn set_max(&self, value: u32) -> Result<(), u32> {
        self.max.set(value)
    }

    /// Задача 2.
    pub fn max(&self) -> Option<u32> {
        self.max.get().copied()
    }
}

/// Задача 3.
pub fn tidy_name(name: &str) -> Cow<'_, str> {
    let trimmed = name.trim();
    if trimmed.len() == name.len() {
        Cow::Borrowed(name)
    } else {
        Cow::Owned(trimmed.to_string())
    }
}

/// Словарь для задачи 4.
pub static WORDS: LazyLock<Vec<&str>> = LazyLock::new(|| vec!["кот", "пёс", "бык"]);

/// Задача 4.
pub fn word_count() -> usize {
    WORDS.len()
}

/// Задача 4.
pub fn has_word(word: &str) -> bool {
    WORDS.contains(&word)
}

/// Документ для задачи 5.
#[derive(Default)]
pub struct Document {
    pub title: String,
    reads: Cell<u32>,
    reviewers: OnceCell<Vec<String>>,
}

impl Document {
    /// Задача 5.
    pub fn new(title: &str) -> Self {
        Document {
            title: String::from(title),
            reads: Cell::new(0),
            reviewers: OnceCell::new(),
        }
    }

    /// Задача 5.
    pub fn title(&self) -> &str {
        self.reads.set(self.reads.get() + 1);
        &self.title
    }

    /// Задача 5.
    pub fn set_reviewers(&self, names: Vec<String>) -> bool {
        self.reviewers.set(names).is_ok()
    }

    /// Задача 5.
    pub fn reviewers(&self) -> Vec<String> {
        match self.reviewers.get() {
            Some(names) => names.clone(),
            None => Vec::new(),
        }
    }
}

#[cfg(test)]
#[path = "../lesson_06_tests.rs"]
mod tests;
