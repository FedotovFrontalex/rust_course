//! Задачи урока 7.6. Остальные умные указатели.
//!
//! Проверка из папки `practice`: `cargo test lesson_06`.

use std::borrow::Cow;
use std::cell::{Cell, OnceCell};
use std::sync::LazyLock;

/// Счётчик нажатий.
#[derive(Default)]
#[allow(dead_code)]
pub struct Clicks {
    count: Cell<u32>,
}

impl Clicks {
    /// Создаёт счётчик с нулём нажатий.
    pub fn new() -> Self {
        Clicks {
            count: Cell::new(0),
        }
    }

    /// Задача 1. Регистрирует нажатие.
    pub fn click(&self) {
        // TODO: self.count.set(self.count.get() + 1);
        todo!()
    }

    /// Задача 1. Число нажатий.
    pub fn total(&self) -> u32 {
        // TODO: self.count.get()
        todo!()
    }

    /// Задача 1. Обнуляет счётчик и возвращает прежнее значение.
    pub fn reset(&self) -> u32 {
        // TODO: self.count.take()
        todo!()
    }
}

/// Предел, который задаётся один раз.
#[derive(Default)]
#[allow(dead_code)]
pub struct Limits {
    max: OnceCell<u32>,
}

impl Limits {
    /// Создаёт пустые пределы.
    pub fn new() -> Self {
        Limits {
            max: OnceCell::new(),
        }
    }

    /// Задача 2. Записывает предел; при повторной записи возвращает `Err` с новым значением.
    #[allow(unused_variables)]
    pub fn set_max(&self, value: u32) -> Result<(), u32> {
        // TODO: self.max.set(value)
        todo!()
    }

    /// Задача 2. Предел, если он задан.
    pub fn max(&self) -> Option<u32> {
        // TODO: self.max.get().copied() — get даёт ссылку, а нужно само число
        todo!()
    }
}

/// Задача 3. Обрезает пробелы по краям: заимствование без копии, если пробелов не было.
#[allow(unused_variables)]
pub fn tidy_name(name: &str) -> Cow<'_, str> {
    // TODO: name.trim(), сравнение длин, Cow::Borrowed или Cow::Owned
    todo!()
}

/// Словарь для задачи 4.
pub static WORDS: LazyLock<Vec<&str>> = LazyLock::new(|| vec!["кот", "пёс", "бык"]);

/// Задача 4. Число слов словаря.
pub fn word_count() -> usize {
    // TODO: WORDS.len()
    todo!()
}

/// Задача 4. Есть ли слово в словаре.
#[allow(unused_variables)]
pub fn has_word(word: &str) -> bool {
    // TODO: WORDS.contains(&word)
    todo!()
}

/// Документ для задачи 5.
#[derive(Default)]
#[allow(dead_code)]
pub struct Document {
    pub title: String,
    reads: Cell<u32>,
    reviewers: OnceCell<Vec<String>>,
}

impl Document {
    /// Создаёт документ с названием.
    pub fn new(title: &str) -> Self {
        Document {
            title: String::from(title),
            reads: Cell::new(0),
            reviewers: OnceCell::new(),
        }
    }

    /// Задача 5 со звёздочкой. Название; каждое чтение увеличивает счётчик.
    pub fn title(&self) -> &str {
        // TODO: self.reads.set(self.reads.get() + 1); self.title.as_str()
        todo!()
    }

    /// Задача 5 со звёздочкой. Записывает рецензентов один раз.
    #[allow(unused_variables)]
    pub fn set_reviewers(&self, names: Vec<String>) -> bool {
        // TODO: self.reviewers.set(names).is_ok()
        todo!()
    }

    /// Задача 5 со звёздочкой. Копия списка рецензентов; пустой вектор, если их нет.
    pub fn reviewers(&self) -> Vec<String> {
        // TODO: self.reviewers.get().map(…) или Vec::new()
        todo!()
    }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_06_tests.rs"]
mod tests;
