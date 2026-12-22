//! Эталонные решения задач урока 5.5.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_05`.

use std::f64::consts::PI;

pub trait Shape {
    fn name(&self) -> String;

    fn area(&self) -> f64;
}

pub struct Rect {
    pub width: f64,
    pub height: f64,
}

pub struct Circle {
    pub radius: f64,
}

/// Задача 1.
impl Shape for Rect {
    fn name(&self) -> String {
        format!("прямоугольник {} на {}", self.width, self.height)
    }

    fn area(&self) -> f64 {
        self.width * self.height
    }
}

/// Задача 1.
impl Shape for Circle {
    fn name(&self) -> String {
        format!("круг радиуса {}", self.radius)
    }

    fn area(&self) -> f64 {
        PI * self.radius * self.radius
    }
}

/// Задача 2.
pub fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    let mut total = 0.0;
    for shape in shapes {
        total += shape.area();
    }
    total
}

/// Задача 3.
pub fn make_shape(kind: &str) -> Box<dyn Shape> {
    if kind == "круг" {
        Box::new(Circle { radius: 1.0 })
    } else {
        Box::new(Rect {
            width: 1.0,
            height: 1.0,
        })
    }
}

/// Задача 4.
pub fn largest_shape(shapes: &[Box<dyn Shape>]) -> &dyn Shape {
    let mut best: &dyn Shape = &*shapes[0];
    for shape in shapes {
        if shape.area() > best.area() {
            best = &**shape;
        }
    }
    best
}

/// Умение называть себя.
pub trait Animal {
    fn name(&self) -> String;
}

pub struct Cat {
    pub name: String,
}

impl Animal for Cat {
    fn name(&self) -> String {
        self.name.clone()
    }
}

pub struct Dog {
    pub name: String,
}

/// Задача 5.
impl Animal for Dog {
    fn name(&self) -> String {
        self.name.clone()
    }
}

/// Задача 5.
#[derive(Default)]
pub struct Zoo {
    animals: Vec<Box<dyn Animal>>,
}

impl Zoo {
    /// Задача 5.
    pub fn new() -> Self {
        Zoo::default()
    }

    /// Задача 5.
    pub fn add(&mut self, animal: Box<dyn Animal>) {
        self.animals.push(animal);
    }

    /// Задача 5.
    pub fn names(&self) -> Vec<String> {
        let mut names = Vec::new();
        for animal in &self.animals {
            names.push(animal.name());
        }
        names
    }
}

#[cfg(test)]
#[path = "../lesson_05_tests.rs"]
mod tests;
