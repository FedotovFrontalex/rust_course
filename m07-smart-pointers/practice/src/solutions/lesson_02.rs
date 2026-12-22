//! Эталонные решения задач урока 7.2.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_02`.

use std::ops::{Deref, DerefMut};

/// Задача 1.
pub struct Celsius(pub f64);

impl Deref for Celsius {
    type Target = f64;

    /// Задача 1.
    fn deref(&self) -> &f64 {
        &self.0
    }
}

/// Задача 2.
pub struct Numbers(pub Vec<i32>);

impl Deref for Numbers {
    type Target = Vec<i32>;

    /// Задача 2.
    fn deref(&self) -> &Vec<i32> {
        &self.0
    }
}

impl DerefMut for Numbers {
    /// Задача 2.
    fn deref_mut(&mut self) -> &mut Vec<i32> {
        &mut self.0
    }
}

/// Задача 3.
pub struct Connection<'a> {
    pub host: String,
    pub log: &'a mut Vec<String>,
}

impl Drop for Connection<'_> {
    /// Задача 3.
    fn drop(&mut self) {
        self.log.push(format!("закрыто: {}", self.host));
    }
}

/// Задача 4.
pub struct Session<'a> {
    pub user: String,
    pub log: &'a mut Vec<String>,
}

impl Deref for Session<'_> {
    type Target = str;

    /// Задача 4.
    fn deref(&self) -> &str {
        &self.user
    }
}

impl Drop for Session<'_> {
    /// Задача 4.
    fn drop(&mut self) {
        self.log.push(format!("выход: {}", self.user));
    }
}

/// Задача 5.
pub struct FixedStack<T> {
    pub items: Vec<T>,
}

impl<T> Deref for FixedStack<T> {
    type Target = [T];

    /// Задача 5.
    fn deref(&self) -> &[T] {
        &self.items
    }
}

impl<T> DerefMut for FixedStack<T> {
    /// Задача 5.
    fn deref_mut(&mut self) -> &mut [T] {
        &mut self.items
    }
}

#[cfg(test)]
#[path = "../lesson_02_tests.rs"]
mod tests;
