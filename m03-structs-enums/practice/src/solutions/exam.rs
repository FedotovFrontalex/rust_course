//! Эталонные решения практических задач экзамена по модулю 3.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.

use std::f64::consts::PI;

/// Отрезок целых чисел от `start` до `end` включительно.
pub struct Span {
    pub start: u32,
    pub end: u32,
}

impl Span {
    /// Задача 1.
    pub fn length(&self) -> u32 {
        self.end - self.start + 1
    }

    /// Задача 1.
    pub fn contains(&self, point: u32) -> bool {
        point >= self.start && point <= self.end
    }

    /// Задача 1.
    pub fn point(value: u32) -> Self {
        Span {
            start: value,
            end: value,
        }
    }
}

/// Фигура: круг с радиусом, прямоугольник или ничего.
pub enum Figure {
    Circle(f64),
    Rectangle(f64, f64),
    Nothing,
}

/// Задача 2.
pub fn area(figure: &Figure) -> f64 {
    match figure {
        Figure::Circle(radius) => PI * radius * radius,
        Figure::Rectangle(width, height) => width * height,
        Figure::Nothing => 0.0,
    }
}

/// Задача 3.
pub fn first_negative(values: &[i32]) -> Option<i32> {
    for &value in values {
        if value < 0 {
            return Some(value);
        }
    }
    None
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
