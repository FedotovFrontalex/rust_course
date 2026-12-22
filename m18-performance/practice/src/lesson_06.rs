//! Задачи урока 18.6. «Память и раскладка».
//!
//! Проверка из папки `practice`: `cargo test lesson_06`.
//!
//! Размеры типов и раскладка структур — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Размер типа в байтах.
pub fn type_size<T>() -> usize {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Порядок полей с дырами: 24 байта на 64-битной машине.
#[derive(Debug, PartialEq)]
#[repr(C)]
pub struct BadOrder {
    pub flag: bool,
    pub number: u64,
    pub flag2: bool,
}

/// Задача 2: порядок повторяет `BadOrder` — переставьте поля
/// (`u64` первым, оба `bool` подряд), чтобы тест увидел 16 байт.
#[derive(Debug, PartialEq)]
#[repr(C)]
pub struct GoodOrder {
    pub flag: bool,
    pub number: u64,
    pub flag2: bool,
}

/// Задача 3. Ниша `Option<bool>`.
pub fn niche_works() -> bool {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Дополнение до выравнивания.
#[allow(unused_variables)]
pub fn pad_to_alignment(field_bytes: usize, align: usize) -> usize {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Точка для массива структур.
#[derive(Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Задача 5 со звёздочкой. Сумма x по массиву структур.
#[allow(unused_variables)]
pub fn sum_x_points(points: &[Point]) -> f64 {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

/// Задача 5 со звёздочкой. Сумма по отдельному массиву x.
#[allow(unused_variables)]
pub fn sum_x_soa(xs: &[f64]) -> f64 {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_06_tests.rs"]
mod tests;
