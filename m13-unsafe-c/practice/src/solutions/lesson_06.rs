//! Эталонные решения задач урока 13.6.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_06`.
//!
//! Атрибут `#[unsafe(no_mangle)]` здесь и в задачах не ставится: иначе
//! компоновщик увидел бы одноимённые символы дважды.

use std::ffi::{CStr, CString};
use std::panic::catch_unwind;
use std::slice;

use libc::{c_char, c_int};

/// Задача 1. Модуль числа через функцию C `abs`.
pub fn absolute(value: i32) -> Option<i32> {
    if value == i32::MIN {
        return None;
    }

    // SAFETY: любое число, кроме `i32::MIN`, для функции корректно.
    Some(unsafe { libc::abs(value) })
}

/// Задача 2. Длина строки по подсчёту самой C: сколько байтов увидит `strlen`.
pub fn c_length(text: &str) -> Option<usize> {
    let text = CString::new(text).ok()?;

    // SAFETY: `text` завершена нулевым байтом и живёт во время вызова.
    Some(unsafe { libc::strlen(text.as_ptr()) })
}

/// Задача 3. Считает слова в строке, которую передал код на C.
///
/// Нулевой указатель и строка не в UTF-8 дают `-1`.
///
/// # Safety
///
/// `text` должен быть нулевым указателем или указывать на строку,
/// завершённую нулевым байтом.
pub unsafe extern "C" fn word_count(text: *const c_char) -> c_int {
    if text.is_null() {
        return -1;
    }

    // SAFETY: корректность указателя гарантирует вызывающий код.
    let Ok(text) = (unsafe { CStr::from_ptr(text) }).to_str() else {
        return -1;
    };

    text.split_whitespace().count() as c_int
}

/// Задача 4. Сумма массива, который передал код на C.
///
/// Нулевой указатель, неположительное количество и сумма, которая не
/// помещается в `c_int`, дают `0`.
///
/// # Safety
///
/// При положительном `count` массив `values` должен содержать `count` элементов.
pub unsafe extern "C" fn sum(values: *const c_int, count: c_int) -> c_int {
    if values.is_null() || count <= 0 {
        return 0;
    }

    // SAFETY: в массиве `count` элементов по договорённости с вызывающим кодом.
    let values = unsafe { slice::from_raw_parts(values, count as usize) };

    values
        .iter()
        .try_fold(0i32, |total, value| total.checked_add(*value))
        .unwrap_or(0)
}

/// Задача 5 со звёздочкой. Среднее элементов массива, который передал код на C.
///
/// Возвращает `i32::MIN`, если среднее вычислить нельзя: нулевой указатель,
/// неположительное количество или паника внутри вычисления.
///
/// # Safety
///
/// При положительном `count` массив `values` должен содержать `count` элементов.
pub unsafe extern "C" fn average(values: *const c_int, count: c_int) -> c_int {
    if values.is_null() || count <= 0 {
        return i32::MIN;
    }

    // SAFETY: в массиве `count` элементов по договорённости с вызывающим кодом.
    let values = unsafe { slice::from_raw_parts(values, count as usize) };

    // Страховка: паника не пересечёт границу с соглашением "C".
    let result = catch_unwind(|| {
        let total: i64 = values.iter().map(|value| i64::from(*value)).sum();

        (total / i64::from(count)) as c_int
    });

    result.unwrap_or(i32::MIN)
}

#[cfg(test)]
#[path = "../lesson_06_tests.rs"]
mod tests;
