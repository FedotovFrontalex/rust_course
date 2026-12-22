//! Эталонные решения задач урока 9.1.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_01`.

/// Цитата из чужого текста.
#[derive(Default)]
pub struct Quote<'a> {
    pub text: &'a str,
}

impl<'a> Quote<'a> {
    /// Создаёт цитату из текста.
    pub fn new(text: &'a str) -> Self {
        Quote { text }
    }

    /// Задача 1.
    pub fn len(&self) -> usize {
        self.text.chars().count()
    }

    /// Задача 1.
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// Задача 2.
    pub fn starts_with(&self, prefix: &str) -> bool {
        self.text.starts_with(prefix)
    }

    /// Задача 2.
    pub fn words(&self) -> Vec<&'a str> {
        self.text.split_whitespace().collect()
    }
}

/// Пара строк с независимыми сроками.
pub struct Pair<'a, 'b> {
    pub left: &'a str,
    pub right: &'b str,
}

impl<'a, 'b> Pair<'a, 'b> {
    /// Задача 3.
    pub fn longer(&self) -> &str {
        if self.left.len() >= self.right.len() {
            self.left
        } else {
            self.right
        }
    }

    /// Задача 3.
    pub fn left(&self) -> &'a str {
        self.left
    }
}

/// Владеющая заметка.
pub struct Note {
    pub text: String,
}

/// Задача 4.
pub fn make_note(text: &str) -> Note {
    Note {
        text: String::from(text),
    }
}

/// Задача 4.
pub fn borrow(note: &Note) -> Quote<'_> {
    Quote {
        text: note.text.as_str(),
    }
}

/// Задача 5 со звёздочкой.
pub fn filter_lines<'a>(lines: &'a [&'a str], min: usize) -> Vec<&'a str> {
    let mut kept = Vec::new();
    for line in lines.iter() {
        if line.chars().count() >= min {
            kept.push(*line);
        }
    }
    kept
}

/// Задача 5 со звёздочкой.
pub fn longest<'a>(lines: &'a [&'a str]) -> Option<&'a str> {
    let mut best: Option<&'a str> = None;
    for line in lines.iter() {
        let longer = match best {
            Some(current) => line.len() > current.len(),
            None => true,
        };
        if longer {
            best = Some(*line);
        }
    }
    best
}

#[cfg(test)]
#[path = "../lesson_01_tests.rs"]
mod tests;
