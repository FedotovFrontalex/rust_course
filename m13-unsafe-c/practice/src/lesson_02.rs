//! Задачи урока 13.2. Сырые указатели.
//!
//! Проверка из папки `practice`: `cargo test lesson_02`.

/// Задача 1. Сумма элементов через `as_ptr()` и разыменование.
#[allow(unused_variables)]
pub fn sum_raw(values: &[u32]) -> u32 {
    // TODO: решите задачу 1
    todo!()
}

/// Задача 2. Элемент по индексу или `None`: граница проверяется безопасным кодом.
#[allow(unused_variables)]
pub fn at_raw(values: &[i32], index: usize) -> Option<i32> {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. Меняет местами первый и последний элементы через `ptr::swap`.
#[allow(unused_variables)]
pub fn swap_ends(values: &mut [i32]) {
    // TODO: решите задачу 3
    todo!()
}

/// Задача 4. Считает указатели, которые не нулевые.
#[allow(unused_variables)]
pub fn non_null_count(pointers: &[*const i32]) -> usize {
    // TODO: решите задачу 4
    todo!()
}

/// Задача 5 со звёздочкой. Копирует начало `source` в `target`, возвращает число элементов.
#[allow(unused_variables)]
pub fn copy_prefix(source: &[u32], target: &mut [u32]) -> usize {
    // TODO: решите задачу 5
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_02_tests.rs"]
mod tests;
