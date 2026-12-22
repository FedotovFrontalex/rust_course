//! Эталонные решения задач урока 13.5.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_05`.
//! Проверка через Miri: `cargo +nightly miri test lesson_05`.

use std::mem::{offset_of, size_of};
use std::num::{NonZeroU16, NonZeroU32};
use std::ptr;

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
    [
        offset_of!(Header, version),
        offset_of!(Header, length),
        offset_of!(Header, flags),
    ]
}

/// Задача 1. Размер `Header`.
pub fn header_size() -> usize {
    size_of::<Header>()
}

/// Задача 2. Точка, которую пишет библиотека на C как `float x; uint8_t y; float z;`.
#[allow(dead_code)]
#[repr(C)]
pub struct Point {
    pub x: f32,
    pub y: u8,
    pub z: f32,
}

/// Задача 2. Смещения полей `Point`: `x`, `y`, `z`.
pub fn point_offsets() -> [usize; 3] {
    [
        offset_of!(Point, x),
        offset_of!(Point, y),
        offset_of!(Point, z),
    ]
}

/// Задача 3. Номер порта: ноль не используется.
#[allow(dead_code)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Port(pub NonZeroU16);

/// Задача 3. Размеры `Port` и `Option<Port>`.
pub fn port_sizes() -> [usize; 2] {
    [size_of::<Port>(), size_of::<Option<Port>>()]
}

/// Задача 4. Сколько байтов экономит ниша на `count` элементах.
pub fn saved_bytes(count: usize) -> usize {
    let wide = size_of::<Option<u32>>();
    let narrow = size_of::<Option<NonZeroU32>>();

    (wide - narrow) * count
}

/// Задача 5 со звёздочкой. Читает `Header` из байтов, записанных в формате C.
pub fn parse_header(bytes: &[u8]) -> Option<Header> {
    if bytes.len() < size_of::<Header>() {
        return None;
    }

    let pointer = bytes.as_ptr().cast::<Header>();

    // SAFETY: выше проверили, что в `bytes` не меньше `size_of::<Header>()` байт;
    // `Header` содержит только целые числа, поэтому любое их содержимое корректно,
    // а `read_unaligned` не требует выравнивания.
    Some(unsafe { ptr::read_unaligned(pointer) })
}

#[cfg(test)]
#[path = "../lesson_05_tests.rs"]
mod tests;
