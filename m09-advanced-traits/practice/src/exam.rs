//! Экзамен по модулю 9. Практические задачи.
//!
//! Проверка из папки `practice`: `cargo test exam`.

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

// Задача 1. Реализуйте `Shape` для `Rectangle`: название «прямоугольник»,
// площадь — произведение сторон.

/// Треугольник.
pub struct Triangle {
    /// Основание.
    pub base: u32,
    /// Высота.
    pub height: u32,
}

// Задача 1. Реализуйте `Shape` для `Triangle`: название «треугольник»,
// площадь — половина произведения основания на высоту.

/// Задача 1. Строка отчёта: «прямоугольник: площадь 12».
#[allow(unused_variables)]
pub fn describe<S>(shape: &S) -> String
where
    S: Shape,
    S::Unit: Display,
{
    // TODO: решите задачу 1
    todo!()
}

/// Запись каталога: название и метки.
pub struct Entry {
    title: String,
    tags: Vec<String>,
}

impl Entry {
    /// Задача 2. Создаёт запись с названием и без меток.
    #[allow(unused_variables)]
    pub fn new(title: impl Into<String>) -> Self {
        // TODO: решите задачу 2
        todo!()
    }

    /// Задача 2. Добавляет метку и возвращает запись — для цепочки.
    #[allow(unused_variables, unused_mut)]
    pub fn with_tag(mut self, tag: impl Into<String>) -> Self {
        // TODO: решите задачу 2
        todo!()
    }

    /// Задача 2. Название или метку, содержащие фрагмент; иначе `None`.
    #[allow(unused_variables)]
    pub fn find(&self, query: impl AsRef<str>) -> Option<&str> {
        // TODO: решите задачу 2
        todo!()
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

    /// Задача 3. Устанавливает сессию.
    pub fn connect(self) -> Session<Online> {
        // TODO: решите задачу 3
        todo!()
    }
}

impl Session<Online> {
    /// Задача 3. Отправляет сообщение: счётчик растёт на единицу.
    #[allow(unused_variables)]
    pub fn send(&mut self, message: &str) {
        // TODO: решите задачу 3
        todo!()
    }

    /// Задача 3. Завершает сессию.
    pub fn disconnect(self) -> Session<Offline> {
        // TODO: решите задачу 3
        todo!()
    }
}

impl<S> Session<S> {
    /// Задача 3. Имя пользователя.
    pub fn user(&self) -> &str {
        // TODO: решите задачу 3
        todo!()
    }

    /// Задача 3. Число отправленных сообщений.
    pub fn sent(&self) -> usize {
        // TODO: решите задачу 3
        todo!()
    }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
