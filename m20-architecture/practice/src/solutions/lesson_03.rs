//! Эталонные решения задач урока 20.3. «Идиомы языка».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_03`.

/// Задача 1. Стадии заказа — дано.
#[derive(Debug, PartialEq, Copy, Clone)]
pub enum Stage {
    Draft,
    Paid,
    Shipped,
}

/// Задача 1. Допустимый переход.
pub fn valid_transition(from: Stage, to: Stage) -> bool {
    matches!(
        (from, to),
        (Stage::Draft, Stage::Paid) | (Stage::Paid, Stage::Shipped)
    )
}

/// Задача 2. Гард области — дан.
pub struct ScopeGuard<'a> {
    log: &'a mut Vec<String>,
}

/// Задача 2. Доступ к логу под гардом — дан.
impl ScopeGuard<'_> {
    pub fn log(&mut self) -> &mut Vec<String> {
        self.log
    }
}

/// Задача 2. Освобождение в Drop — дано.
impl Drop for ScopeGuard<'_> {
    fn drop(&mut self) {
        self.log.push(String::from("конец"));
    }
}

/// Задача 2. Тело работы — дано.
pub fn work(log: &mut Vec<String>) {
    log.push(String::from("работа"));
}

/// Задача 2. Зона с гардом.
pub fn scope_work(log: &mut Vec<String>) {
    let mut guard = ScopeGuard { log };
    guard.log().push(String::from("начало"));
    work(guard.log());
}

/// Задача 3. Типаж-расширение — дан.
pub trait TextExt {
    fn shout(&self) -> String;
}

/// Задача 3. Расширение строк.
impl TextExt for str {
    fn shout(&self) -> String {
        format!("{}!", self.to_uppercase())
    }
}

/// Задача 4. Перечисление фигур — дано.
#[derive(Debug, PartialEq)]
pub enum Shape {
    Circle(f64),
    Square(f64),
}

/// Задача 4. Типаж площади — дан.
pub trait Area {
    fn area(&self) -> f64;
}

/// Задача 4. Диспетчеризация перечислением.
impl Area for Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(radius) => std::f64::consts::PI * radius * radius,
            Shape::Square(side) => side * side,
        }
    }
}

/// Задача 5 со звёздочкой. Расширение среза — дан.
pub trait SliceExt {
    fn second_max(&self) -> Option<i64>;
}

/// Задача 5 со звёздочкой. Второй максимум.
impl SliceExt for [i64] {
    fn second_max(&self) -> Option<i64> {
        let mut unique: Vec<i64> = self.to_vec();
        unique.sort_unstable();
        unique.dedup();
        if unique.len() >= 2 {
            Some(unique[unique.len() - 2])
        } else {
            None
        }
    }
}

#[cfg(test)]
#[path = "../lesson_03_tests.rs"]
mod tests;
