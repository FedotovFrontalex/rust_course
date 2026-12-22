//! Эталонные решения задач урока 13.1.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_01`.

/// Небезопасная функция для задачи 1: читает элемент без проверки границы.
///
/// # Safety
///
/// `index` должен быть меньше `values.len()`.
pub unsafe fn pick_unchecked(values: &[u32], index: usize) -> u32 {
    // SAFETY: за границы отвечает вызывающий.
    unsafe { *values.get_unchecked(index) }
}

/// Функция из стандартной библиотеки C для задачи 2.
unsafe extern "C" {
    fn sqrt(value: f64) -> f64;
}

/// Идентификатор, который читается и как число, и как массив байтов (задача 3).
#[derive(Clone, Copy)]
pub union Id {
    pub number: u32,
    pub bytes: [u8; 4],
}

/// Задача 1. Проверка границы — обычный безопасный код до небезопасной части.
pub fn pick(values: &[u32], index: usize) -> Option<u32> {
    if index >= values.len() {
        return None;
    }

    // SAFETY: выше проверили, что `index` меньше длины среза.
    let value = unsafe { pick_unchecked(values, index) };

    Some(value)
}

/// Задача 2. Вызов внешней функции спрятан в безопасной обёртке.
pub fn root(value: f64) -> f64 {
    // SAFETY: `sqrt` — функция стандартной библиотеки C; любой аргумент допустим.
    unsafe { sqrt(value) }
}

/// Задача 3. Создать значение можно безопасно; чтение поля объединения — нет.
pub fn id_bytes(number: u32) -> [u8; 4] {
    let id = Id { number };

    // SAFETY: оба поля — четырёхбайтовые числа, любое расположение битов допустимо.
    unsafe { id.bytes }
}

/// Задача 4 со звёздочкой. Чётность длины проверена, значит `mid` не больше длины.
pub fn split_evenly(values: &[u32]) -> Option<(&[u32], &[u32])> {
    if values.len() % 2 != 0 {
        return None;
    }

    // SAFETY: середина чётного среза не превышает его длину.
    let halves = unsafe { values.split_at_unchecked(values.len() / 2) };

    Some(halves)
}

#[cfg(test)]
#[path = "../lesson_01_tests.rs"]
mod tests;
