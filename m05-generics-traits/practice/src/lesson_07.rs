//! Задачи урока 5.7. Перегрузка операторов.
//!
//! Проверка из папки `practice`: `cargo test lesson_07`.

use std::fmt;
use std::ops::{Add, Index, IndexMut, Mul};

#[derive(Debug, PartialEq)]
pub struct Vector {
    pub x: i32,
    pub y: i32,
}

/// Задача 1. Сложение векторов: координаты складываются.
///
/// Пример: `(1, 2)` плюс `(10, 20)` даёт `(11, 22)`.
impl Add for Vector {
    type Output = Vector;

    fn add(self, rhs: Vector) -> Vector {
        // TODO: Vector { x: self.x + rhs.x, y: self.y + rhs.y }
        todo!()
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

/// Задача 2. Позиция плюс шаг.
///
/// Пример: `(5, 5)` плюс шаг `(3, -2)` даёт `(8, 3)`.
impl Add<Delta> for Position {
    type Output = Position;

    fn add(self, rhs: Delta) -> Position {
        // TODO: Position { x: self.x + rhs.dx, y: self.y + rhs.dy }
        todo!()
    }
}

/// Задача 3. Масштабирование вектора.
///
/// Пример: `(3, -2)`, умноженный на 2, даёт `(6, -4)`.
impl Mul<i32> for Vector {
    type Output = Vector;

    fn mul(self, rhs: i32) -> Vector {
        // TODO: обе координаты умножаются на rhs
        todo!()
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

/// Задача 4. Чтение часов по названию дня.
impl Index<&str> for Schedule {
    type Output = u32;

    fn index(&self, name: &str) -> &u32 {
        // TODO: match self.position(name) { Some(index) => &self.hours[index], None => panic!(…) }
        todo!()
    }
}

/// Задача 4. Изменение часов по названию дня.
impl IndexMut<&str> for Schedule {
    fn index_mut(&mut self, name: &str) -> &mut u32 {
        // TODO: то же самое, но &mut self.hours[index]
        todo!()
    }
}

/// Задача 5 со звёздочкой. Обёртка вокруг вектора чисел.
pub struct Reversed(pub Vec<i32>);

/// Задача 5 со звёздочкой. Числа в обратном порядке через пробел.
impl fmt::Display for Reversed {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // TODO: переберите self.0 с конца и соедините через пробел
        todo!()
    }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_07_tests.rs"]
mod tests;
