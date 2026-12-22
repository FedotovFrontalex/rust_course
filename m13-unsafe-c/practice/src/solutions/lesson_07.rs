//! Эталонные решения задач урока 13.7.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_07`.
//! Проверка через Miri: `cargo +nightly miri test lesson_07`.

use std::mem::forget;
use std::ptr;
use std::slice;

/// Задача 1. Список, в котором всегда есть хотя бы один элемент.
pub struct NonEmpty {
    items: Vec<u32>,
}

impl NonEmpty {
    /// Создаёт список с одним элементом — единственный конструктор.
    pub fn new(head: u32) -> Self {
        Self { items: vec![head] }
    }

    /// Добавляет элемент в конец.
    pub fn push(&mut self, value: u32) {
        self.items.push(value);
    }

    /// Возвращает последний элемент, опираясь на инвариант «список непуст».
    pub fn last(&self) -> &u32 {
        // SAFETY: список непуст — обещание типа, выполненное в `new` и хранимое `pop`.
        unsafe { self.items.get_unchecked(self.items.len() - 1) }
    }

    /// Удаляет последний элемент, если он не единственный.
    pub fn pop(&mut self) -> Option<u32> {
        if self.items.len() == 1 {
            return None;
        }

        self.items.pop()
    }
}

/// Задача 2. Отрезок `[start, end)`: начало не больше конца.
pub struct Span {
    start: u32,
    end: u32,
}

impl Span {
    /// Создаёт отрезок; `None`, если начало больше конца.
    pub fn new(start: u32, end: u32) -> Option<Self> {
        if start > end {
            return None;
        }

        Some(Self { start, end })
    }

    /// Возвращает длину отрезка.
    pub fn length(self) -> u32 {
        // SAFETY: `new` не создаёт отрезок, у которого начало больше конца.
        unsafe { self.len_unchecked() }
    }

    /// Вычисляет длину без проверки переполнения.
    ///
    /// # Safety
    ///
    /// `start` не должен быть больше `end`.
    unsafe fn len_unchecked(self) -> u32 {
        // SAFETY: обещание выполняет вызывающий код.
        unsafe { self.end.unchecked_sub(self.start) }
    }
}

/// Задачи 3–5. Владелец блока байтов в куче: память освобождается в `Drop`.
pub struct Buffer {
    pointer: *mut u8,
    size: usize,
}

impl Buffer {
    /// Создаёт блок из `size` нулевых байтов.
    pub fn zeros(size: usize) -> Self {
        let mut data = vec![0u8; size];
        let pointer = data.as_mut_ptr();

        // Владение памятью переходит к `Buffer`.
        forget(data);

        Self { pointer, size }
    }

    /// Отдаёт байты только для чтения.
    pub fn as_slice(&self) -> &[u8] {
        // SAFETY: указатель получен из вектора длины `size`; память живёт, пока жив `Buffer`.
        unsafe { slice::from_raw_parts(self.pointer, self.size) }
    }

    /// Заполняет блок одним значением.
    pub fn fill(&mut self, byte: u8) {
        // SAFETY: как в `as_slice`; `&mut self` даёт право менять байты.
        unsafe { slice::from_raw_parts_mut(self.pointer, self.size) }.fill(byte);
    }
}

// SAFETY: `Buffer` — единственный владелец памяти; после переноса в другой поток
// прежний поток теряет к указателю доступ.
unsafe impl Send for Buffer {}

impl Clone for Buffer {
    fn clone(&self) -> Self {
        let mut copy = Buffer::zeros(self.size);

        // SAFETY: источник и копия занимают разные блоки по `size` байтов.
        unsafe { ptr::copy_nonoverlapping(self.pointer, copy.pointer, self.size) };

        copy
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        // SAFETY: указатель и размер взяты у `vec![0; size]`, ёмкость равна длине.
        drop(unsafe { Vec::from_raw_parts(self.pointer, self.size, self.size) });
    }
}

#[cfg(test)]
#[path = "../lesson_07_tests.rs"]
mod tests;
