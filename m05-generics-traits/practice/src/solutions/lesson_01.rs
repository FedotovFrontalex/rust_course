//! Эталонные решения задач урока 5.1.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_01`.

/// Задача 1.
pub fn twice<T: Clone>(value: T) -> (T, T) {
    (value.clone(), value)
}

/// Задача 2.
pub fn max_of<T: PartialOrd>(first: T, second: T) -> T {
    if first > second {
        first
    } else {
        second
    }
}

/// Задача 3.
pub struct Triple<T> {
    pub first: T,
    pub second: T,
    pub third: T,
}

impl<T> Triple<T> {
    /// Задача 3.
    pub fn new(first: T, second: T, third: T) -> Self {
        Triple {
            first,
            second,
            third,
        }
    }

    /// Задача 3.
    pub fn rotate(&mut self) {
        std::mem::swap(&mut self.first, &mut self.second);
        std::mem::swap(&mut self.second, &mut self.third);
    }
}

impl Triple<i32> {
    /// Задача 3.
    pub fn sum(&self) -> i32 {
        self.first + self.second + self.third
    }
}

/// Задача 4.
pub fn first_index<T: PartialEq>(items: &[T], target: &T) -> Option<usize> {
    let mut index = 0;
    for item in items {
        if item == target {
            return Some(index);
        }
        index += 1;
    }
    None
}

/// Задача 5.
pub struct Holder<T> {
    value: T,
}

impl<T> Holder<T> {
    /// Задача 5.
    pub fn new(value: T) -> Self {
        Holder { value }
    }

    /// Задача 5.
    pub fn into_inner(self) -> T {
        self.value
    }

    /// Задача 5.
    pub fn map<U>(self, change: fn(T) -> U) -> Holder<U> {
        Holder::new(change(self.value))
    }
}

#[cfg(test)]
#[path = "../lesson_01_tests.rs"]
mod tests;
