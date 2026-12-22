//! Задачи урока 6.6. Свои итераторы.
//!
//! Проверка из папки `practice`: `cargo test lesson_06`.

/// Задача 1. Обратный отсчёт.
///
/// Итератор отдаёт числа от `remaining` до 1.
pub struct Countdown {
    pub remaining: u32,
}

impl Iterator for Countdown {
    type Item = u32;

    /// Задача 1.
    fn next(&mut self) -> Option<u32> {
        // TODO: если remaining == 0 — None; иначе отдать число и уменьшить счётчик
        todo!()
    }
}

/// Задача 2. Группа участников.
pub struct Group {
    pub members: Vec<String>,
}

impl Group {
    /// Создаёт группу из списка участников.
    pub fn new(members: Vec<String>) -> Self {
        Group { members }
    }

    /// Итератор по ссылкам на участников.
    ///
    /// Пример: для группы из «Анна» и «Борис» обходит обоих.
    pub fn iter(&self) -> impl Iterator<Item = &String> {
        // TODO: self.members.iter()
        std::iter::from_fn(|| todo!("решите задачу"))
    }
}

impl<'a> IntoIterator for &'a Group {
    type Item = &'a String;
    type IntoIter = std::slice::Iter<'a, String>;

    /// Задача 2.
    fn into_iter(self) -> Self::IntoIter {
        // TODO: self.members.iter()
        todo!()
    }
}

/// Задача 3. Чётные до предела.
///
/// Верните итератор по чётным числам от 0 до `limit`, не включая предел.
///
/// Пример: для предела 7 — числа 0, 2, 4, 6.
#[allow(unused_variables)]
pub fn evens_up_to(limit: u32) -> impl Iterator<Item = u32> {
    // TODO: (0..limit).filter(…)
    std::iter::from_fn(|| todo!("решите задачу"))
}

/// Задача 4. Длинные слова.
///
/// Верните итератор по словам текста, которые длиннее `minimum`.
///
/// Пример: «кот бегемот пёсик» и минимум 3 дают «бегемот» и «пёсик».
#[allow(unused_variables)]
pub fn words_longer_than<'a>(text: &'a str, minimum: usize) -> impl Iterator<Item = &'a str> {
    // TODO: text.split_whitespace().filter(move |word| word.len() > minimum)
    std::iter::from_fn(|| todo!("решите задачу"))
}

/// Задача 5 со звёздочкой. Непустые строки.
#[allow(dead_code)]
pub struct NonEmptyLines<'a> {
    lines: std::str::Lines<'a>,
}

impl<'a> NonEmptyLines<'a> {
    /// Создаёт итератор по непустым строкам текста.
    pub fn new(text: &'a str) -> Self {
        NonEmptyLines {
            lines: text.lines(),
        }
    }
}

impl<'a> Iterator for NonEmptyLines<'a> {
    type Item = &'a str;

    /// Задача 5.
    fn next(&mut self) -> Option<&'a str> {
        // TODO: берите строки из self.lines.next(), пропуская пустые
        todo!()
    }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_06_tests.rs"]
mod tests;
