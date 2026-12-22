//! Задачи урока 5.3. Стандартные типажи.
//!
//! Проверка из папки `practice`: `cargo test lesson_03`.

use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};

pub struct Point {
    pub x: i32,
    pub y: i32,
}

/// Задача 1. Печать точки: «(3, 4)».
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // TODO: write!(f, "({}, {})", self.x, self.y)
        todo!()
    }
}

#[derive(Debug)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

/// Задача 2. Значение по умолчанию: «localhost» и 8080.
impl Default for Config {
    fn default() -> Self {
        // TODO: Config { host: String::from("localhost"), port: 8080 }
        todo!()
    }
}

#[derive(Debug, Eq)]
pub struct Login {
    pub value: String,
}

/// Задача 3. Равенство без учёта регистра.
impl PartialEq for Login {
    fn eq(&self, other: &Self) -> bool {
        // TODO: сравните value.to_lowercase() у обоих
        todo!()
    }
}

/// Задача 5 со звёздочкой. Хеш, согласованный с равенством.
impl Hash for Login {
    fn hash<H: Hasher>(&self, state: &mut H) {
        // TODO: self.value.to_lowercase().hash(state)
        todo!()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

/// Задача 4. Порядок версий: меньше та, у которой меньше номер.
impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        // TODO: (self.major, self.minor, self.patch).cmp(&(other.major, other.minor, other.patch))
        todo!()
    }
}

/// Задача 4. Частичное сравнение обращается к полному.
impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        // TODO: Some(self.cmp(other))
        todo!()
    }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_03_tests.rs"]
mod tests;
