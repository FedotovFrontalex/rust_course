//! Эталонные решения задач урока 6.6.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_06`.

/// Задача 1.
pub struct Countdown {
    pub remaining: u32,
}

impl Iterator for Countdown {
    type Item = u32;

    /// Задача 1.
    fn next(&mut self) -> Option<u32> {
        if self.remaining == 0 {
            None
        } else {
            let value = self.remaining;
            self.remaining -= 1;
            Some(value)
        }
    }
}

/// Задача 2.
pub struct Group {
    pub members: Vec<String>,
}

impl Group {
    /// Задача 2.
    pub fn new(members: Vec<String>) -> Self {
        Group { members }
    }

    /// Задача 2.
    pub fn iter(&self) -> impl Iterator<Item = &String> {
        self.members.iter()
    }
}

impl<'a> IntoIterator for &'a Group {
    type Item = &'a String;
    type IntoIter = std::slice::Iter<'a, String>;

    /// Задача 2.
    fn into_iter(self) -> Self::IntoIter {
        self.members.iter()
    }
}

/// Задача 3.
pub fn evens_up_to(limit: u32) -> impl Iterator<Item = u32> {
    (0..limit).filter(|value| value % 2 == 0)
}

/// Задача 4.
pub fn words_longer_than<'a>(text: &'a str, minimum: usize) -> impl Iterator<Item = &'a str> {
    text.split_whitespace()
        .filter(move |word| word.chars().count() > minimum)
}

/// Задача 5.
#[allow(dead_code)]
pub struct NonEmptyLines<'a> {
    lines: std::str::Lines<'a>,
}

impl<'a> NonEmptyLines<'a> {
    /// Задача 5.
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
        loop {
            match self.lines.next() {
                Some(line) if !line.trim().is_empty() => return Some(line),
                Some(_) => continue,
                None => return None,
            }
        }
    }
}

#[cfg(test)]
#[path = "../lesson_06_tests.rs"]
mod tests;
