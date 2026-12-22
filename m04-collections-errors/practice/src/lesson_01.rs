//! Задачи урока 4.1. `Vec<T>`.
//!
//! Проверка из папки `practice`: `cargo test lesson_01`.

/// Задача 1. Из среза в вектор.
///
/// Создайте пустой `Vec` и заполните его элементами среза по порядку.
///
/// Пример: `build_vector(&[3, 1, 2])` возвращает вектор `[3, 1, 2]`.
#[allow(unused_variables)]
pub fn build_vector(values: &[i32]) -> Vec<i32> {
    // TODO: let mut result = Vec::new();
    // TODO: в цикле добавьте каждый элемент методом push
    // TODO: верните result
    todo!()
}

/// Задача 2. Только чётные.
///
/// Верните новый вектор из чётных чисел в том же порядке.
///
/// Пример: `evens(&[1, 2, 3, 4, 6, 7])` возвращает `[2, 4, 6]`.
#[allow(unused_variables)]
pub fn evens(values: &[i32]) -> Vec<i32> {
    // TODO: в цикле добавляйте в новый вектор только значения с чётным остатком
    todo!()
}

/// Задача 3. Удвоить все.
///
/// Умножьте каждый элемент вектора на два.
///
/// Пример: вектор `[1, 2, 3]` после вызова равен `[2, 4, 6]`.
#[allow(unused_variables)]
pub fn double_all(values: &mut Vec<i32>) {
    // TODO: for value in values { *value = *value * 2; }
}

/// Задача 4. Последний элемент.
///
/// Верните копию последнего элемента или `None` для пустого среза.
///
/// Пример: `last(&[4, 8, 15])` возвращает `Some(15)`.
#[allow(unused_variables)]
pub fn last(values: &[i32]) -> Option<i32> {
    // TODO: проверьте values.is_empty()
    // TODO: последний элемент — values[values.len() - 1]
    todo!()
}

/// Задача 5 со звёздочкой. Сдвиг влево.
///
/// Переставьте первый элемент в конец. Пустой вектор и вектор
/// из одного элемента не меняются.
///
/// Пример: `vec![1, 2, 3, 4]` после вызова равен `[2, 3, 4, 1]`.
#[allow(unused_variables)]
pub fn rotate_left(values: &mut Vec<i32>) {
    // TODO: если элементов больше одного, уберите первый методом remove(0)
    // TODO: и добавьте его в конец методом push
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_01_tests.rs"]
mod tests;
