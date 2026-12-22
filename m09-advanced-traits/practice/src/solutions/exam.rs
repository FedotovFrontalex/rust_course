//! Эталонные решения практических задач экзамена по модулю 9.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.

use std::fmt::Display;

/// Фигура, у которой измеряют площадь.
pub trait Shape {
    /// В чём измеряется площадь.
    type Unit;

    /// Название фигуры для отчёта.
    const NAME: &'static str;

    /// Площадь фигуры.
    fn area(&self) -> Self::Unit;
}

/// Прямоугольник.
pub struct Rectangle {
    /// Ширина.
    pub width: u32,
    /// Высота.
    pub height: u32,
}

/// Задача 1.
impl Shape for Rectangle {
    type Unit = u32;

    const NAME: &'static str = "прямоугольник";

    fn area(&self) -> Self::Unit {
        self.width * self.height
    }
}

/// Треугольник.
pub struct Triangle {
    /// Основание.
    pub base: u32,
    /// Высота.
    pub height: u32,
}

/// Задача 1.
impl Shape for Triangle {
    type Unit = u32;

    const NAME: &'static str = "треугольник";

    fn area(&self) -> Self::Unit {
        self.base * self.height / 2
    }
}

/// Задача 1. Константа и площадь доступны через параметр `S`.
pub fn describe<S>(shape: &S) -> String
where
    S: Shape,
    S::Unit: Display,
{
    format!("{}: площадь {}", S::NAME, shape.area())
}

/// Запись каталога: название и метки.
pub struct Entry {
    title: String,
    tags: Vec<String>,
}

impl Entry {
    /// Задача 2.
    pub fn new(title: impl Into<String>) -> Self {
        Entry {
            title: title.into(),
            tags: Vec::new(),
        }
    }

    /// Задача 2. Потребляющий метод: возвращает запись для цепочки.
    pub fn with_tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }

    /// Задача 2. Результат заимствован у записи.
    pub fn find(&self, query: impl AsRef<str>) -> Option<&str> {
        let query = query.as_ref();
        if self.title.contains(query) {
            return Some(&self.title);
        }
        self.tags
            .iter()
            .find(|tag| tag.contains(query))
            .map(|tag| tag.as_str())
    }
}

/// Сессия не установлена.
pub struct Offline;

/// Сессия установлена.
pub struct Online;

/// Сессия пользователя со статусом.
pub struct Session<S> {
    user: String,
    sent: usize,
    state: S,
}

impl Session<Offline> {
    /// Начинает сессию: пользователь назван, сообщений нет.
    pub fn start(user: impl Into<String>) -> Self {
        Session {
            user: user.into(),
            sent: 0,
            state: Offline,
        }
    }

    /// Задача 3. Переход забирает значение и переносит поля.
    pub fn connect(self) -> Session<Online> {
        Session {
            user: self.user,
            sent: self.sent,
            state: Online,
        }
    }
}

impl Session<Online> {
    /// Задача 3.
    pub fn send(&mut self, message: &str) {
        let _ = message;
        self.sent += 1;
    }

    /// Задача 3.
    pub fn disconnect(self) -> Session<Offline> {
        Session {
            user: self.user,
            sent: self.sent,
            state: Offline,
        }
    }
}

impl<S> Session<S> {
    /// Задача 3. Общие методы читают поля, не меняя состояния.
    pub fn user(&self) -> &str {
        &self.user
    }

    /// Задача 3.
    pub fn sent(&self) -> usize {
        self.sent
    }
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
