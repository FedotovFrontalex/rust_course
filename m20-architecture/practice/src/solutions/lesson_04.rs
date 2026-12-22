//! Эталонные решения задач урока 20.4. «Статическая или динамическая диспетчеризация».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_04`.

/// Задача 1. Выбор формы.
pub fn choose_dispatch(known_at_compile: bool, heterogeneous: bool) -> &'static str {
    match (known_at_compile, heterogeneous) {
        (true, _) => "статическая: дженерик",
        (false, true) => "динамическая: Box<dyn>",
        (false, false) => "статическая: дженерик",
    }
}

/// Задача 2. Признаки dyn-совместимости.
pub fn dyn_problem(kind: &str) -> &'static str {
    match kind {
        "generic_method" => "метод с дженериком не попадает в vtable",
        "self_by_value" => "метод с Self по значению несовместим без Self: Sized",
        "plain_method" => "обычный метод совместим",
        _ => "неизвестный признак",
    }
}

/// Задача 3. Дженерик под любые типы.
pub fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    let mut rest = items.iter().copied();
    let mut best = rest.next()?;
    for item in rest {
        if item > best {
            best = item;
        }
    }
    Some(best)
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
pub fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|shape| shape.area()).sum()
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
pub fn total_static(cubes: &[Cube]) -> f64 {
    cubes.iter().map(Volume::volume).sum()
}

/// Задача 5 со звёздочкой. Сумма объёмов динамически.
pub fn total_dyn(cubes: &[Box<dyn Volume>]) -> f64 {
    cubes.iter().map(|cube| cube.volume()).sum()
}

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;
