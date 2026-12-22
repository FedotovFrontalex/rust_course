//! Задачи урока 13.5. Раскладка типов.
//!
//! Проверка из папки `practice`: `cargo test lesson_05`.
//! Проверка через Miri: `cargo +nightly miri test lesson_05`.

use std::num::NonZeroU16;

/// Задачи 1 и 5. Заголовок пакета в формате C.
///
/// Поля — только целые числа, поэтому любое содержимое структуры корректно.
#[allow(dead_code)]
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub version: u8,
    pub length: u32,
    pub flags: u16,
}

/// Задача 1. Смещения полей `Header`: `version`, `length`, `flags`.
pub fn header_offsets() -> [usize; 3] {
    // TODO: решите задачу 1
    todo!()
}

/// Задача 1. Размер `Header`.
pub fn header_size() -> usize {
    // TODO: решите задачу 1
    todo!()
}

/// Задача 2. Точка, которую пишет библиотека на C как `float x; uint8_t y; float z;`.
// TODO: решите задачу 2 — добавьте атрибут раскладки
#[allow(dead_code)]
pub struct Point {
    pub x: f32,
    pub y: u8,
    pub z: f32,
}

/// Задача 2. Смещения полей `Point`: `x`, `y`, `z`.
pub fn point_offsets() -> [usize; 3] {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. Номер порта: ноль не используется.
#[allow(dead_code)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Port(pub NonZeroU16);

/// Задача 3. Размеры `Port` и `Option<Port>`.
pub fn port_sizes() -> [usize; 2] {
    // TODO: решите задачу 3
    todo!()
}

/// Задача 4. Сколько байтов экономит ниша на `count` элементах.
#[allow(unused_variables)]
pub fn saved_bytes(count: usize) -> usize {
    // TODO: решите задачу 4
    todo!()
}

/// Задача 5 со звёздочкой. Читает `Header` из байтов, записанных в формате C.
#[allow(unused_variables)]
pub fn parse_header(bytes: &[u8]) -> Option<Header> {
    // TODO: решите задачу 5
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_05_tests.rs"]
mod tests;
