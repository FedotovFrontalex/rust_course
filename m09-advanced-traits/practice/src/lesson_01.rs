//! Задачи урока 9.1. Времена жизни в структурах.
//!
//! Проверка из папки `practice`: `cargo test lesson_01`.

/// Цитата из чужого текста.
#[derive(Default)]
pub struct Quote<'a> {
    /// Текст, которым владеет кто-то другой.
    pub text: &'a str,
}

impl<'a> Quote<'a> {
    /// Создаёт цитату из текста.
    pub fn new(text: &'a str) -> Self {
        Quote { text }
    }

    /// Задача 1. Число символов цитаты.
    ///
    /// Пример: «кот пёс» даёт 7.
    pub fn len(&self) -> usize {
        // TODO: решите задачу
        todo!()
    }

    /// Задача 1. Пуста ли цитата.
    pub fn is_empty(&self) -> bool {
        // TODO: решите задачу
        todo!()
    }

    /// Задача 2. Начинается ли цитата с данного префикса.
    ///
    /// Пример: «кот пёс» начинается с «кот» и не начинается с «пёс».
    #[allow(unused_variables)]
    pub fn starts_with(&self, prefix: &str) -> bool {
        // TODO: решите задачу
        todo!()
    }

    /// Задача 2. Слова цитаты — каждое живёт столько же, сколько исходный текст.
    pub fn words(&self) -> Vec<&'a str> {
        // TODO: решите задачу
        todo!()
    }
}

/// Пара строк с независимыми сроками.
pub struct Pair<'a, 'b> {
    /// Левая строка.
    pub left: &'a str,
    /// Правая строка.
    pub right: &'b str,
}

impl<'a, 'b> Pair<'a, 'b> {
    /// Задача 3. Более длинная строка; при равенстве — левая.
    pub fn longer(&self) -> &str {
        // TODO: решите задачу
        todo!()
    }

    /// Задача 3. Левая строка с её собственным сроком.
    pub fn left(&self) -> &'a str {
        // TODO: решите задачу
        todo!()
    }
}

/// Владеющая заметка.
pub struct Note {
    /// Текст, принадлежащий заметке.
    pub text: String,
}

/// Задача 4. Создаёт заметку — копирует текст.
#[allow(unused_variables)]
pub fn make_note(text: &str) -> Note {
    // TODO: решите задачу
    todo!()
}

/// Задача 4. Заимствующий вид заметки.
#[allow(unused_variables)]
pub fn borrow(note: &Note) -> Quote<'_> {
    // TODO: решите задачу
    todo!()
}

/// Задача 5 со звёздочкой. Строки не короче `min`.
///
/// Пример: из «кот», «пёсик», «бык», «лошадка» при минимуме 4
/// остаются «пёсик» и «лошадка».
#[allow(unused_variables)]
pub fn filter_lines<'a>(lines: &'a [&'a str], min: usize) -> Vec<&'a str> {
    // TODO: решите задачу
    todo!()
}

/// Задача 5 со звёздочкой. Самая длинная строка; пусто — `None`.
#[allow(unused_variables)]
pub fn longest<'a>(lines: &'a [&'a str]) -> Option<&'a str> {
    // TODO: решите задачу
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_01_tests.rs"]
mod tests;
