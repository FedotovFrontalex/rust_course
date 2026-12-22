//! Задачи урока 5.5. Динамическая диспетчеризация.
//!
//! Проверка из папки `practice`: `cargo test lesson_05`.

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

/// Задача 1. Имя и площадь прямоугольника.
impl Shape for Rect {
    fn name(&self) -> String {
        // TODO: format!("прямоугольник {} на {}", self.width, self.height)
        todo!()
    }

    fn area(&self) -> f64 {
        // TODO: self.width * self.height
        todo!()
    }
}

/// Задача 1. Имя и площадь круга.
impl Shape for Circle {
    fn name(&self) -> String {
        // TODO: format!("круг радиуса {}", self.radius)
        todo!()
    }

    fn area(&self) -> f64 {
        // TODO: PI * self.radius * self.radius — используйте std::f64::consts::PI
        todo!()
    }
}

/// Задача 2. Сумма площадей фигур разных типов.
///
/// Пример: прямоугольник 3 на 4 и круг радиуса 1 дают около 15,14.
#[allow(unused_variables)]
pub fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    // TODO: for shape in shapes { total += shape.area(); }
    todo!()
}

/// Задача 3. Круг радиуса 1 для слова «круг», иначе прямоугольник 1 на 1.
#[allow(unused_variables)]
pub fn make_shape(kind: &str) -> Box<dyn Shape> {
    // TODO: if kind == "круг" { Box::new(Circle { radius: 1.0 }) } else { ... }
    todo!()
}

/// Задача 4. Ссылка на фигуру с наибольшей площадью.
#[allow(unused_variables)]
pub fn largest_shape(shapes: &[Box<dyn Shape>]) -> &dyn Shape {
    // TODO: let mut best: &dyn Shape = &shapes[0]; обновляйте best в цикле
    todo!()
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

/// Задача 5 со звёздочкой. Реализуйте умение для собаки.
impl Animal for Dog {
    fn name(&self) -> String {
        // TODO: self.name.clone()
        todo!()
    }
}

/// Задача 5 со звёздочкой. Зоопарк с животными разных типов.
#[derive(Default)]
#[allow(dead_code)]
pub struct Zoo {
    animals: Vec<Box<dyn Animal>>,
}

impl Zoo {
    /// Задача 5 со звёздочкой. Пустой зоопарк.
    pub fn new() -> Self {
        // TODO: Zoo::default()
        todo!()
    }

    /// Задача 5 со звёздочкой. Принимает животное любого типа.
    #[allow(unused_variables)]
    pub fn add(&mut self, animal: Box<dyn Animal>) {
        // TODO: self.animals.push(animal)
        todo!()
    }

    /// Задача 5 со звёздочкой. Имена животных в порядке добавления.
    pub fn names(&self) -> Vec<String> {
        // TODO: соберите name() каждого животного
        todo!()
    }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_05_tests.rs"]
mod tests;
