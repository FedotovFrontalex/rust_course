//! Эталонные решения задач урока 13.4.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_04`.
//! Проверка через Miri: `cargo +nightly miri test lesson_04`.

use std::cell::UnsafeCell;
use std::ptr;
use std::slice;

/// Задача 1. Складывает байты «исключающим или».
pub fn checksum(bytes: &[u8]) -> u8 {
    let base = bytes.as_ptr();
    let mut sum = 0;

    for index in 0..bytes.len() {
        // SAFETY: `index` меньше длины среза; чтение данных не меняет.
        sum ^= unsafe { *base.add(index) };
    }

    sum
}

/// Задача 2. Делит срез на две непересекающиеся изменяемые части.
pub fn halves(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    let pointer = values.as_mut_ptr();

    assert!(mid <= len);

    // SAFETY: [0, mid) и [mid, len) не пересекаются, оба указателя внутри среза.
    unsafe {
        (
            slice::from_raw_parts_mut(pointer, mid),
            slice::from_raw_parts_mut(pointer.add(mid), len - mid),
        )
    }
}

/// Задача 3. Счётчик, который меняется через общую ссылку.
pub struct SharedCounter {
    count: UnsafeCell<u32>,
}

impl SharedCounter {
    /// Обнуляет счётчик.
    pub fn zero() -> Self {
        Self { count: UnsafeCell::new(0) }
    }

    /// Читает счётчик.
    pub fn get(&self) -> u32 {
        // SAFETY: других обращений к счётчику в этот момент нет.
        unsafe { *self.count.get() }
    }

    /// Увеличивает счётчик на единицу.
    pub fn increment(&self) {
        // SAFETY: запись единственная, одновременных обращений к счётчику нет.
        unsafe { *self.count.get() += 1 }
    }
}

/// Задача 4. Записывает в каждый элемент его индекс.
pub fn fill_with_indexes(values: &mut [u32]) {
    let base = values.as_mut_ptr();

    for index in 0..values.len() {
        // SAFETY: `index` меньше длины среза; записи идут в разные элементы.
        unsafe { *base.add(index) = index as u32 };
    }
}

/// Задача 5 со звёздочкой. Меняет половины среза чётной длины местами.
pub fn swap_halves(values: &mut [i32]) {
    if values.len() % 2 != 0 {
        return;
    }

    let mid = values.len() / 2;
    let base = values.as_mut_ptr();

    for index in 0..mid {
        // SAFETY: `index` и `index + mid` внутри среза и всегда различны.
        unsafe { ptr::swap(base.add(index), base.add(index + mid)) };
    }
}

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;
