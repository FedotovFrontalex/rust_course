//! Эталонные решения задач урока 5.2.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_02`.

/// Умение описать себя одной строкой.
pub trait Describe {
    fn describe(&self) -> String;
}

pub struct Student {
    pub name: String,
}

pub struct Teacher {
    pub name: String,
    pub subject: String,
}

/// Задача 1.
impl Describe for Student {
    fn describe(&self) -> String {
        format!("студент {}", self.name)
    }
}

/// Задача 1.
impl Describe for Teacher {
    fn describe(&self) -> String {
        format!("преподаватель {}, {}", self.name, self.subject)
    }
}

/// Заголовок и объявление: `announcement` уже имеет тело по умолчанию.
pub trait Titled {
    fn title(&self) -> String;

    fn announcement(&self) -> String {
        format!("Объявление: {}", self.title())
    }
}

pub struct Film {
    pub title: String,
}

pub struct Urgent {
    pub title: String,
}

/// Задача 2.
impl Titled for Film {
    fn title(&self) -> String {
        self.title.clone()
    }
}

/// Задача 2.
impl Titled for Urgent {
    fn title(&self) -> String {
        self.title.clone()
    }

    fn announcement(&self) -> String {
        format!("Срочно: {}", self.title())
    }
}

/// Умение называть своё имя.
pub trait Named {
    fn name(&self) -> String;
}

pub struct Pet {
    pub name: String,
}

impl Named for Pet {
    fn name(&self) -> String {
        self.name.clone()
    }
}

/// Задача 3.
pub fn longest_name<T: Named>(items: &[T]) -> String {
    let mut best = items[0].name();
    for item in items {
        if item.name().chars().count() > best.chars().count() {
            best = item.name();
        }
    }
    best
}

/// Задача 4.
pub fn greet_all<T>(items: &[T]) -> Vec<String>
where
    T: Named,
{
    let mut greetings = Vec::new();
    for item in items {
        greetings.push(format!("Привет, {}", item.name()));
    }
    greetings
}

/// Умение считать.
pub trait Counted {
    fn count(&self) -> usize;
}

/// Задача 5.
impl<T> Counted for Vec<T> {
    fn count(&self) -> usize {
        self.len()
    }
}

/// Задача 5.
impl Counted for String {
    fn count(&self) -> usize {
        self.chars().count()
    }
}

#[cfg(test)]
#[path = "../lesson_02_tests.rs"]
mod tests;
