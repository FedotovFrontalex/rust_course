//! Эталонные решения задач урока 3.2.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_02`.

/// Прямоугольник со сторонами в сантиметрах.
pub struct Rect {
    pub width: u32,
    pub height: u32,
}

impl Rect {
    /// Задача 1.
    pub fn area(&self) -> u32 {
        self.width * self.height
    }

    /// Задача 2.
    pub fn perimeter(&self) -> u32 {
        2 * (self.width + self.height)
    }

    /// Задача 3.
    pub fn scale(&mut self, factor: u32) {
        self.width = self.width * factor;
        self.height = self.height * factor;
    }

    /// Задача 4.
    pub fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }

    /// Задача 5.
    pub fn fits_inside(&self, outer: &Rect) -> bool {
        self.width <= outer.width && self.height <= outer.height
    }
}

#[cfg(test)]
#[path = "../lesson_02_tests.rs"]
mod tests;
