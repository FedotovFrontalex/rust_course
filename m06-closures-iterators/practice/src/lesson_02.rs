//! Задачи урока 6.2. `Fn`, `FnMut`, `FnOnce`.
//!
//! Проверка из папки `practice`: `cargo test lesson_02`.

/// Задача 1. Преобразование каждого элемента.
///
/// Примените `change` к каждому элементу среза и верните вектор результатов.
///
/// Пример: `transform(&[1, 2, 3], |value| value * 10)` даёт `[10, 20, 30]`.
#[allow(unused_variables)]
pub fn transform(values: &[i32], change: impl Fn(i32) -> i32) -> Vec<i32> {
    // TODO: цикл for, change(*value) и push
    todo!()
}

/// Задача 2. Вызовы по номерам.
///
/// Вызовите `action` `times` раз с номерами от `0` до `times - 1`.
///
/// Пример: после `run_n(4, …)` с замыканием, суммирующим номера, сумма равна 6.
#[allow(unused_variables, unused_mut)]
pub fn run_n(times: usize, mut action: impl FnMut(usize)) {
    // TODO: for index in 0..times { action(index); }
    todo!()
}

/// Задача 3. Фабрика сложения.
///
/// Верните замыкание, которое прибавляет `base` к аргументу.
///
/// Пример: для `base`, равного 5, замыкание даёт 8 для аргумента 3.
#[allow(unused_variables)]
pub fn make_adder(base: i32) -> impl Fn(i32) -> i32 {
    // TODO: move |value| value + base
    #[allow(unused_variables)]
    move |value| -> i32 { todo!("решите задачу") }
}

/// Задача 4. Счётчик с началом.
///
/// Верните замыкание: каждый вызов возвращает очередное число, начиная со `start`.
///
/// Пример: счётчик с началом 10 при трёх вызовах даёт 10, 11, 12.
#[allow(unused_variables)]
pub fn make_counter(start: usize) -> impl FnMut() -> usize {
    // TODO: let mut current = start; move || { … }
    #[allow(unused_variables)]
    move || -> usize { todo!("решите задачу") }
}

/// Задача 5 со звёздочкой. Разделение по признаку.
///
/// Верните пару векторов: элементы, прошедшие проверку, и остальные.
///
/// Пример: для `[1, 2, 3, 4]` и проверки «чётное» — `([2, 4], [1, 3])`.
#[allow(unused_variables)]
pub fn split_by<T: Clone>(items: &[T], check: impl Fn(&T) -> bool) -> (Vec<T>, Vec<T>) {
    // TODO: два вектора; для каждого элемента — if check(item) { … } else { … }
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_02_tests.rs"]
mod tests;
