//! Задачи урока 13.4. Алиасинг.
//!
//! Проверка из папки `practice`: `cargo test lesson_04`.
//! Проверка через Miri: `cargo +nightly miri test lesson_04`.

use std::cell::UnsafeCell;

/// Задача 1. Складывает байты «исключающим или».
#[allow(unused_variables)]
pub fn checksum(bytes: &[u8]) -> u8 {
    // TODO: решите задачу 1
    todo!()
}

/// Задача 2. Делит срез на две непересекающиеся изменяемые части.
#[allow(unused_variables)]
pub fn halves(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. Счётчик, который меняется через общую ссылку.
pub struct SharedCounter {
    #[allow(dead_code)]
    count: UnsafeCell<u32>,
}

impl SharedCounter {
    /// Обнуляет счётчик.
    pub fn zero() -> Self {
        // TODO: решите задачу 3
        todo!()
    }

    /// Читает счётчик.
    pub fn get(&self) -> u32 {
        // TODO: решите задачу 3
        todo!()
    }

    /// Увеличивает счётчик на единицу.
    pub fn increment(&self) {
        // TODO: решите задачу 3
        todo!()
    }
}

/// Задача 4. Записывает в каждый элемент его индекс.
#[allow(unused_variables)]
pub fn fill_with_indexes(values: &mut [u32]) {
    // TODO: решите задачу 4
    todo!()
}

/// Задача 5 со звёздочкой. Меняет половины среза чётной длины местами.
#[allow(unused_variables)]
pub fn swap_halves(values: &mut [i32]) {
    // TODO: решите задачу 5
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_04_tests.rs"]
mod tests;
