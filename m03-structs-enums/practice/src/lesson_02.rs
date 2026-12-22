//! Задачи урока 3.2. Методы.
//!
//! Проверка из папки `practice`: `cargo test lesson_02`.

/// Прямоугольник со сторонами в сантиметрах.
pub struct Rect {
    pub width: u32,
    pub height: u32,
}

impl Rect {
    /// Задача 1. Площадь: произведение сторон.
    pub fn area(&self) -> u32 {
        // TODO: верните self.width * self.height
        todo!()
    }

    /// Задача 2. Периметр: удвоенная сумма сторон.
    pub fn perimeter(&self) -> u32 {
        // TODO: верните 2 * (self.width + self.height)
        todo!()
    }

    /// Задача 3. Увеличение сторон: обе стороны умножаются на число.
    #[allow(unused_variables)]
    pub fn scale(&mut self, factor: u32) {
        // TODO: умножьте self.width и self.height на factor
    }

    /// Задача 4. Квадрат с заданной стороной.
    pub fn square(size: u32) -> Self {
        // TODO: верните Self { width: size, height: size }
        todo!()
    }

    /// Задача 5 со звёздочкой. Помещается ли текущий прямоугольник в другой.
    #[allow(unused_variables)]
    pub fn fits_inside(&self, outer: &Rect) -> bool {
        // TODO: обе стороны не больше сторон outer
        todo!()
    }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_02_tests.rs"]
mod tests;
