//! Задачи урока 7.2. `Deref` и `Drop`.
//!
//! Проверка из папки `practice`: `cargo test lesson_02`.

use std::ops::{Deref, DerefMut};

/// Температура в градусах Цельсия для задачи 1.
pub struct Celsius(pub f64);

/// Задача 1. Разыменование отдаёт число градусов.
impl Deref for Celsius {
    type Target = f64;

    fn deref(&self) -> &f64 {
        // TODO: &self.0
        todo!()
    }
}

/// Список чисел для задачи 2.
pub struct Numbers(pub Vec<i32>);

/// Задача 2. Чтение списка через обёртку.
impl Deref for Numbers {
    type Target = Vec<i32>;

    fn deref(&self) -> &Vec<i32> {
        // TODO: &self.0
        todo!()
    }
}

/// Задача 2. Изменение списка через обёртку.
impl DerefMut for Numbers {
    fn deref_mut(&mut self) -> &mut Vec<i32> {
        // TODO: &mut self.0
        todo!()
    }
}

/// Соединение для задачи 3: при уничтожении пишет в журнал.
pub struct Connection<'a> {
    pub host: String,
    pub log: &'a mut Vec<String>,
}

/// Задача 3. При уничтожении в журнал добавляется «закрыто: <адрес>».
impl Drop for Connection<'_> {
    fn drop(&mut self) {
        // TODO: self.log.push(format!("закрыто: {}", self.host));
        todo!()
    }
}

/// Сеанс пользователя для задачи 4.
pub struct Session<'a> {
    pub user: String,
    pub log: &'a mut Vec<String>,
}

/// Задача 4. Разыменование отдаёт имя пользователя.
impl Deref for Session<'_> {
    type Target = str;

    fn deref(&self) -> &str {
        // TODO: &self.user
        todo!()
    }
}

/// Задача 4. При уничтожении в журнал добавляется «выход: <имя>».
impl Drop for Session<'_> {
    fn drop(&mut self) {
        // TODO: self.log.push(format!("выход: {}", self.user));
        todo!()
    }
}

/// Стек с числами для задачи 5: элементы читаются как срез.
pub struct FixedStack<T> {
    pub items: Vec<T>,
}

/// Задача 5 со звёздочкой. Разыменование отдаёт срез элементов.
impl<T> Deref for FixedStack<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        // TODO: &self.items
        todo!()
    }
}

/// Задача 5 со звёздочкой. Изменяемый срез элементов.
impl<T> DerefMut for FixedStack<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        // TODO: &mut self.items
        todo!()
    }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_02_tests.rs"]
mod tests;
