//! Эталонные решения задач урока 13.2.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_02`.

use std::ptr;

/// Задача 1. Адрес первого элемента взят один раз, сдвиг на индекс остаётся внутри среза.
pub fn sum_raw(values: &[u32]) -> u32 {
    let mut total = 0;
    let base = values.as_ptr();

    for index in 0..values.len() {
        // SAFETY: `index` меньше длины среза, значения инициализированы.
        total += unsafe { *base.add(index) };
    }

    total
}

/// Задача 2. Граница проверена безопасным кодом, чтение — по сдвинутому указателю.
pub fn at_raw(values: &[i32], index: usize) -> Option<i32> {
    if index >= values.len() {
        return None;
    }

    // SAFETY: выше проверили, что `index` внутри среза.
    let value = unsafe { *values.as_ptr().add(index) };

    Some(value)
}

/// Задача 3. Оба указателя вычислены в блоке `unsafe`; длины меньше двух срез не имеет.
pub fn swap_ends(values: &mut [i32]) {
    if values.len() < 2 {
        return;
    }

    // SAFETY: в срезе хотя бы два элемента, значит `last` — адрес последнего из них,
    // а `first` и `last` указывают на разные элементы.
    unsafe {
        let first = values.as_mut_ptr();
        let last = first.add(values.len() - 1);

        ptr::swap(first, last);
    }
}

/// Задача 4. `is_null` безопасен: опасных операций нет.
pub fn non_null_count(pointers: &[*const i32]) -> usize {
    pointers.iter().filter(|pointer| !pointer.is_null()).count()
}

/// Задача 5 со звёздочкой. Срезы не пересекаются: заимствования исключают друг друга.
pub fn copy_prefix(source: &[u32], target: &mut [u32]) -> usize {
    let count = source.len().min(target.len());

    // SAFETY: оба указателя валидны для `count` элементов и выровнены под `u32`.
    unsafe { ptr::copy_nonoverlapping(source.as_ptr(), target.as_mut_ptr(), count) };

    count
}

#[cfg(test)]
#[path = "../lesson_02_tests.rs"]
mod tests;
