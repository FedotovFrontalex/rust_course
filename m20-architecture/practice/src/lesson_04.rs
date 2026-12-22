//! Задачи урока 20.4. «Статическая или динамическая диспетчеризация».
//!
//! Проверка из папки `practice`: `cargo test lesson_04`.
//!
//! Дженерики и типаж-объекты — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Выбор формы.
#[allow(unused_variables)]
pub fn choose_dispatch(known_at_compile: bool, heterogeneous: bool) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Признаки dyn-совместимости.
#[allow(unused_variables)]
pub fn dyn_problem(kind: &str) -> &'static str {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Дженерик под любые типы.
#[allow(unused_variables)]
pub fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Типаж фигур — дан.
pub trait Shape {
    fn area(&self) -> f64;
}

/// Задача 4. Круг — дан.
pub struct Circle(pub f64);

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.0 * self.0
    }
}

/// Задача 4. Квадрат — дан.
pub struct Square(pub f64);

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

/// Задача 4. Сумма по разнородной коллекции.
#[allow(unused_variables)]
pub fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Типаж объёма — дан.
pub trait Volume {
    fn volume(&self) -> f64;
}

/// Задача 5 со звёздочкой. Куб — дан.
pub struct Cube(pub f64);

impl Volume for Cube {
    fn volume(&self) -> f64 {
        self.0 * self.0 * self.0
    }
}

/// Задача 5 со звёздочкой. Сумма объёмов статически.
#[allow(unused_variables)]
pub fn total_static(cubes: &[Cube]) -> f64 {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

/// Задача 5 со звёздочкой. Сумма объёмов динамически.
#[allow(unused_variables)]
pub fn total_dyn(cubes: &[Box<dyn Volume>]) -> f64 {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_04_tests.rs"]
mod tests;
