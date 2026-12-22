//! Задачи урока 13.1. Границы безопасности.
//!
//! Проверка из папки `practice`: `cargo test lesson_01`.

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

/// Задача 1. Безопасная обёртка: `None`, если индекс вне среза.
#[allow(unused_variables)]
pub fn pick(values: &[u32], index: usize) -> Option<u32> {
    // TODO: решите задачу 1
    todo!()
}

/// Задача 2. Вызывает внешнюю функцию `sqrt`.
#[allow(unused_variables)]
pub fn root(value: f64) -> f64 {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. Байты идентификатора в том порядке, в каком они лежат в памяти.
#[allow(unused_variables)]
pub fn id_bytes(number: u32) -> [u8; 4] {
    // TODO: решите задачу 3
    todo!()
}

/// Задача 4 со звёздочкой. Срез чётной длины делится пополам без проверки границы;
/// для нечётной длины — `None`.
#[allow(unused_variables)]
pub fn split_evenly(values: &[u32]) -> Option<(&[u32], &[u32])> {
    // TODO: решите задачу 4
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_01_tests.rs"]
mod tests;
