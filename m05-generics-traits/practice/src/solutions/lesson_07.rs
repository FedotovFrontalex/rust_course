//! Эталонные решения задач урока 5.7.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_07`.

use std::fmt;
use std::ops::{Add, Index, IndexMut, Mul};

#[derive(Debug, PartialEq)]
pub struct Vector {
    pub x: i32,
    pub y: i32,
}

/// Задача 1.
impl Add for Vector {
    type Output = Vector;

    fn add(self, rhs: Vector) -> Vector {
        Vector {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, PartialEq)]
pub struct Delta {
    pub dx: i32,
    pub dy: i32,
}

/// Задача 2.
impl Add<Delta> for Position {
    type Output = Position;

    fn add(self, rhs: Delta) -> Position {
        Position {
            x: self.x + rhs.dx,
            y: self.y + rhs.dy,
        }
    }
}

/// Задача 3.
impl Mul<i32> for Vector {
    type Output = Vector;

    fn mul(self, rhs: i32) -> Vector {
        Vector {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

/// Расписание: день недели — число часов.
pub struct Schedule {
    pub names: Vec<&'static str>,
    pub hours: Vec<u32>,
}

impl Schedule {
    /// Расписание «пн — 2, вт — 4, ср — 6».
    pub fn sample() -> Self {
        Schedule {
            names: vec!["пн", "вт", "ср"],
            hours: vec![2, 4, 6],
        }
    }

    /// Номер дня в расписании.
    pub fn position(&self, name: &str) -> Option<usize> {
        let mut index = 0;
        for candidate in &self.names {
            if *candidate == name {
                return Some(index);
            }
            index += 1;
        }
        None
    }
}

/// Задача 4.
impl Index<&str> for Schedule {
    type Output = u32;

    fn index(&self, name: &str) -> &u32 {
        match self.position(name) {
            Some(index) => &self.hours[index],
            None => panic!("нет такого дня: «{}»", name),
        }
    }
}

/// Задача 4.
impl IndexMut<&str> for Schedule {
    fn index_mut(&mut self, name: &str) -> &mut u32 {
        match self.position(name) {
            Some(index) => &mut self.hours[index],
            None => panic!("нет такого дня: «{}»", name),
        }
    }
}

/// Задача 5.
pub struct Reversed(pub Vec<i32>);

/// Задача 5.
impl fmt::Display for Reversed {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut parts = Vec::new();
        let mut index = self.0.len();
        while index > 0 {
            index -= 1;
            parts.push(format!("{}", self.0[index]));
        }
        write!(f, "{}", parts.join(" "))
    }
}

#[cfg(test)]
#[path = "../lesson_07_tests.rs"]
mod tests;
