//! Эталонные решения задач урока 13.3.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_03`.

use std::ptr;

/// Задача 1. Меняет местами значения по двум адресам.
///
/// # Safety
///
/// Оба указателя валидны для чтения и записи и указывают на разные значения.
pub unsafe fn swap_unchecked<T>(a: *mut T, b: *mut T) {
    // SAFETY: валидность и различие адресов гарантирует вызывающий.
    unsafe { ptr::swap(a, b) };
}

/// Возвращает последний элемент среза — для задачи 2.
///
/// # Safety
///
/// Срез не должен быть пустым.
pub unsafe fn last_unchecked(values: &[u32]) -> u32 {
    // SAFETY: непустоту гарантирует вызывающий, индекс `len - 1` внутри среза.
    unsafe { *values.as_ptr().add(values.len() - 1) }
}

/// Задача 2. Проверка пустоты — безопасный код до небезопасной части.
pub fn last(values: &[u32]) -> Option<u32> {
    if values.is_empty() {
        return None;
    }

    // SAFETY: выше проверили, что срез непуст.
    let value = unsafe { last_unchecked(values) };

    Some(value)
}

/// Задачи 3 и 5. Значение, которое можно разобрать на байты и собрать обратно.
///
/// # Safety
///
/// `from_bytes` обязана вернуть корректное значение для любого набора байтов,
/// а `to_bytes` — байты, из которых `from_bytes` даёт то же значение.
pub unsafe trait ByteView: Sized {
    /// Собирает значение из четырёх байтов.
    ///
    /// # Safety
    ///
    /// Любые четыре байта допустимы: реализация отвечает за корректность результата.
    unsafe fn from_bytes(bytes: [u8; 4]) -> Self;

    /// Разбирает значение в байты.
    ///
    /// # Safety
    ///
    /// Возвращает байты, из которых `from_bytes` даёт то же значение.
    unsafe fn to_bytes(&self) -> [u8; 4];
}

/// Задача 3. Отношение, сохранённое как 32-битное число.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ratio(pub u32);

// SAFETY: `Ratio` хранит `u32`, любое значение которого корректно.
unsafe impl ByteView for Ratio {
    unsafe fn from_bytes(bytes: [u8; 4]) -> Self {
        Ratio(u32::from_le_bytes(bytes))
    }

    unsafe fn to_bytes(&self) -> [u8; 4] {
        self.0.to_le_bytes()
    }
}

/// Задача 4. Единственный владелец значения в куче.
pub struct Owner {
    value: *mut u32,
}

impl Owner {
    /// Размещает значение в куче.
    pub fn new(value: u32) -> Self {
        Self { value: Box::into_raw(Box::new(value)) }
    }

    /// Читает значение.
    pub fn get(&self) -> u32 {
        // SAFETY: `value` получен из `Box::into_raw` в `new` и живёт, пока жив `Owner`.
        unsafe { *self.value }
    }
}

// SAFETY: `Owner` — единственный владелец значения; после переноса в другой поток
// прежний поток теряет к нему доступ.
unsafe impl Send for Owner {}

impl Drop for Owner {
    fn drop(&mut self) {
        // SAFETY: значение получено из `Box::into_raw` и освобождается ровно один раз.
        drop(unsafe { Box::from_raw(self.value) });
    }
}

/// Задача 5 со звёздочкой. Флаг: корректны только значения 0 и 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flag {
    Off,
    On,
}

// SAFETY: `from_bytes` превращает любые байты в один из двух корректных вариантов,
// а `to_bytes` возвращает 0 или 1 — числа, которые `from_bytes` читает обратно.
unsafe impl ByteView for Flag {
    unsafe fn from_bytes(bytes: [u8; 4]) -> Self {
        if u32::from_le_bytes(bytes) == 0 {
            Flag::Off
        } else {
            Flag::On
        }
    }

    unsafe fn to_bytes(&self) -> [u8; 4] {
        match self {
            Flag::Off => [0; 4],
            Flag::On => [1, 0, 0, 0],
        }
    }
}

#[cfg(test)]
#[path = "../lesson_03_tests.rs"]
mod tests;
