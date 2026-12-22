//! Эталонные решения задач урока 5.3.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_03`.

use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};

pub struct Point {
    pub x: i32,
    pub y: i32,
}

/// Задача 1.
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

#[derive(Debug)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

/// Задача 2.
impl Default for Config {
    fn default() -> Self {
        Config {
            host: String::from("localhost"),
            port: 8080,
        }
    }
}

#[derive(Debug, Eq)]
pub struct Login {
    pub value: String,
}

/// Задача 3.
impl PartialEq for Login {
    fn eq(&self, other: &Self) -> bool {
        self.value.to_lowercase() == other.value.to_lowercase()
    }
}

/// Задача 5.
impl Hash for Login {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.value.to_lowercase().hash(state);
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

/// Задача 4.
impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch).cmp(&(other.major, other.minor, other.patch))
    }
}

/// Задача 4.
impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
#[path = "../lesson_03_tests.rs"]
mod tests;
