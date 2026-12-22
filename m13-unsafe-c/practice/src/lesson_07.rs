//! Задачи урока 13.7. Безопасные обёртки.
//!
//! Проверка из папки `practice`: `cargo test lesson_07`.
//! Проверка через Miri: `cargo +nightly miri test lesson_07`.

use std::mem::forget;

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
        // TODO: решите задачу 1
        todo!()
    }

    /// Удаляет последний элемент, если он не единственный.
    pub fn pop(&mut self) -> Option<u32> {
        // TODO: решите задачу 1
        todo!()
    }
}

/// Задача 2. Отрезок `[start, end)`: начало не больше конца.
pub struct Span {
    start: u32,
    end: u32,
}

impl Span {
    /// Создаёт отрезок; `None`, если начало больше конца.
    #[allow(unused_variables)]
    pub fn new(start: u32, end: u32) -> Option<Self> {
        // TODO: решите задачу 2
        todo!()
    }

    /// Возвращает длину отрезка.
    pub fn length(self) -> u32 {
        // TODO: решите задачу 2 — вызовите `len_unchecked`
        todo!()
    }

    /// Вычисляет длину без проверки переполнения.
    ///
    /// # Safety
    ///
    /// `start` не должен быть больше `end`.
    #[allow(dead_code)]
    unsafe fn len_unchecked(self) -> u32 {
        // SAFETY: обещание выполняет вызывающий код.
        unsafe { self.end.unchecked_sub(self.start) }
    }
}

/// Задачи 3–5. Владелец блока байтов в куче: память освобождается в `Drop`.
#[allow(dead_code)]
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
        // TODO: решите задачу 3
        todo!()
    }

    /// Заполняет блок одним значением.
    #[allow(unused_variables)]
    pub fn fill(&mut self, byte: u8) {
        // TODO: решите задачу 3
        todo!()
    }
}

// TODO: решите задачу 4 — разрешите передачу `Buffer` в другой поток

/// Задача 5 со звёздочкой. Копия владеет собственной памятью.
impl Clone for Buffer {
    fn clone(&self) -> Self {
        // TODO: решите задачу 5
        todo!()
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        // TODO: решите задачу 3 — соберите вектор обратно и дайте ему уничтожиться
        todo!()
    }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_07_tests.rs"]
mod tests;
