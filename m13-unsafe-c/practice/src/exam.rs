//! Практические задачи экзамена Модуля 13.
//!
//! Проверка из папки `practice`: `cargo test exam`.
//! Проверка через Miri: `cargo +nightly miri test exam`.

use libc::{c_char, c_int};

/// Задача 1. Индекс первого вхождения `value` или `None`.
#[allow(unused_variables)]
pub fn find(value: i32, values: &[i32]) -> Option<usize> {
    // TODO: решите задачу 1
    todo!()
}

/// Задача 2. Делит срез на три равные непересекающиеся изменяемые части.
#[allow(unused_variables)]
pub fn thirds(values: &mut [i32]) -> Option<(&mut [i32], &mut [i32], &mut [i32])> {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. Считает английские гласные в строке, которую передал код на C.
///
/// Нулевой указатель и строка не в UTF-8 дают `-1`.
///
/// # Safety
///
/// `text` должен быть нулевым указателем или указывать на строку,
/// завершённую нулевым байтом.
// TODO: решите задачу 3 — добавьте соглашение о вызове `extern "C"`
#[allow(unused_variables)]
pub unsafe fn count_vowels(text: *const c_char) -> c_int {
    // TODO: решите задачу 3
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
