//! Эталонные решения практических задач экзамена Модуля 13.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.
//! Проверка через Miri: `cargo +nightly miri test exam`.

use std::ffi::CStr;
use std::panic::catch_unwind;
use std::slice;

use libc::{c_char, c_int};

/// Задача 1. Индекс первого вхождения `value` или `None`.
pub fn find(value: i32, values: &[i32]) -> Option<usize> {
    let base = values.as_ptr();
    let mut pointer = base;

    // SAFETY: длина среза — законный сдвиг: позиция сразу за последним элементом.
    let end = unsafe { base.add(values.len()) };

    while pointer != end {
        // SAFETY: `pointer` не дошёл до `end`, значит, указывает на элемент среза.
        if unsafe { *pointer } == value {
            // SAFETY: оба указателя указывают на элементы одного среза.
            return Some(unsafe { pointer.offset_from(base) as usize });
        }

        // SAFETY: до `end` остался хотя бы один элемент, сдвиг остаётся в границах.
        pointer = unsafe { pointer.add(1) };
    }

    None
}

/// Задача 2. Делит срез на три равные непересекающиеся изменяемые части.
pub fn thirds(values: &mut [i32]) -> Option<(&mut [i32], &mut [i32], &mut [i32])> {
    if values.len() % 3 != 0 {
        return None;
    }

    let third = values.len() / 3;
    let pointer = values.as_mut_ptr();

    // SAFETY: части [0, third), [third, 2 * third) и [2 * third, len) не пересекаются,
    // все указатели находятся внутри среза.
    Some(unsafe {
        (
            slice::from_raw_parts_mut(pointer, third),
            slice::from_raw_parts_mut(pointer.add(third), third),
            slice::from_raw_parts_mut(pointer.add(2 * third), third),
        )
    })
}

/// Задача 3. Считает английские гласные в строке, которую передал код на C.
///
/// Нулевой указатель и строка не в UTF-8 дают `-1`.
///
/// # Safety
///
/// `text` должен быть нулевым указателем или указывать на строку,
/// завершённую нулевым байтом.
pub unsafe extern "C" fn count_vowels(text: *const c_char) -> c_int {
    if text.is_null() {
        return -1;
    }

    // Страховка: паника не пересечёт границу с соглашением "C".
    let count = catch_unwind(|| {
        // SAFETY: корректность указателя гарантирует вызывающий код.
        let Ok(text) = (unsafe { CStr::from_ptr(text) }).to_str() else {
            return -1;
        };

        text.chars().filter(|character| "aeiouyAEIOUY".contains(*character)).count() as c_int
    });

    count.unwrap_or(-1)
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
