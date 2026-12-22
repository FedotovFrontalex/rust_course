//! Практические задачи экзамена по модулю 3.
//!
//! Проверка из папки `practice`: `cargo test exam`.

/// Отрезок целых чисел от `start` до `end` включительно.
pub struct Span {
    pub start: u32,
    pub end: u32,
}

impl Span {
    /// Задача 1. Длина отрезка: число целых чисел в нём.
    ///
    /// Пример: отрезок от 3 до 5 имеет длину 3.
    pub fn length(&self) -> u32 {
        // TODO: решите задачу
        todo!()
    }

    /// Задача 1. Принадлежит ли число отрезку.
    #[allow(unused_variables)]
    pub fn contains(&self, point: u32) -> bool {
        // TODO: решите задачу
        todo!()
    }

    /// Задача 1. Отрезок из одного числа.
    #[allow(unused_variables)]
    pub fn point(value: u32) -> Self {
        // TODO: решите задачу
        todo!()
    }
}

/// Фигура: круг с радиусом, прямоугольник или ничего.
pub enum Figure {
    Circle(f64),
    Rectangle(f64, f64),
    Nothing,
}

/// Задача 2. Площадь фигуры; для `Nothing` — 0.
///
/// Пример: площадь прямоугольника 3 на 4 равна 12.
#[allow(unused_variables)]
pub fn area(figure: &Figure) -> f64 {
    // TODO: решите задачу
    todo!()
}

/// Задача 3. Первое отрицательное число среза или `None`.
///
/// Пример: для `[3, -8, 1]` функция возвращает `Some(-8)`.
#[allow(unused_variables)]
pub fn first_negative(values: &[i32]) -> Option<i32> {
    // TODO: решите задачу
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
