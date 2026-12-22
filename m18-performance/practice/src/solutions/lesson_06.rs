//! Эталонные решения задач урока 18.6. «Память и раскладка».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_06`.

/// Задача 1. Размер типа в байтах.
pub fn type_size<T>() -> usize {
    std::mem::size_of::<T>()
}

/// Задача 2. Порядок полей с дырами: 24 байта на 64-битной машине.
#[derive(Debug, PartialEq)]
#[repr(C)]
pub struct BadOrder {
    pub flag: bool,
    pub number: u64,
    pub flag2: bool,
}

/// Задача 2: `u64` первым — оба `bool` идут подряд, padding меньше.
#[derive(Debug, PartialEq)]
#[repr(C)]
pub struct GoodOrder {
    pub number: u64,
    pub flag: bool,
    pub flag2: bool,
}

/// Задача 3. Ниша `Option<bool>`.
pub fn niche_works() -> bool {
    std::mem::size_of::<Option<bool>>() == std::mem::size_of::<bool>()
}

/// Задача 4. Дополнение до выравнивания.
pub fn pad_to_alignment(field_bytes: usize, align: usize) -> usize {
    field_bytes.div_ceil(align) * align
}

/// Задача 5 со звёздочкой. Точка для массива структур.
#[derive(Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Задача 5 со звёздочкой. Сумма x по массиву структур.
pub fn sum_x_points(points: &[Point]) -> f64 {
    points.iter().map(|point| point.x).sum()
}

/// Задача 5 со звёздочкой. Сумма по отдельному массиву x.
pub fn sum_x_soa(xs: &[f64]) -> f64 {
    xs.iter().sum()
}

#[cfg(test)]
#[path = "../lesson_06_tests.rs"]
mod tests;
