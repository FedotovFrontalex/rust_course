//! Задачи урока 4.4. `panic!`.
//!
//! Проверка из папки `practice`: `cargo test lesson_04`.

/// Задача 1. Только положительные.
///
/// Верните число, если оно положительное; иначе запаникуйте
/// с сообщением «ожидалось положительное число, получено N».
///
/// Пример: `must_positive(7)` даёт 7, вызов с нулём паникует.
#[allow(unused_variables)]
pub fn must_positive(number: i32) -> i32 {
    // TODO: assert!(number > 0, "ожидалось положительное число, получено {}", number);
    todo!()
}

/// Задача 2. Значение обязательно.
///
/// Верните число из `Some`; для `None` запаникуйте
/// с сообщением «значение отсутствует».
///
/// Пример: `must_have(Some(5))` даёт 5, `must_have(None)` паникует.
#[allow(unused_variables)]
pub fn must_have(value: Option<i32>) -> i32 {
    // TODO: match value { Some(number) => number, None => panic!("значение отсутствует") }
    // TODO: или value.expect("значение отсутствует")
    todo!()
}

/// Задача 3. Элемент по индексу.
///
/// Верните элемент среза; если индекс за границей, запаникуйте
/// с сообщением «нет элемента с индексом N».
///
/// Пример: для `[10, 20, 30]` и индекса 1 результат — 20.
#[allow(unused_variables)]
pub fn element_at(values: &[i32], index: usize) -> i32 {
    // TODO: if index >= values.len() { panic!(...) }
    todo!()
}

/// Задача 4. Половина чётного.
///
/// Верните половину числа, если оно чётное; иначе запаникуйте
/// с сообщением «число N нечётное».
///
/// Пример: `half_even(8)` даёт 4, `half_even(7)` паникует.
#[allow(unused_variables)]
pub fn half_even(number: i32) -> i32 {
    // TODO: if number % 2 != 0 { panic!(...) }
    todo!()
}

/// Задача 5 со звёздочкой. Строка обязана быть числом.
///
/// Разберите текст в `i32` и верните число; если разбор не удался,
/// запаникуйте с сообщением «не число: «Т»».
///
/// Пример: `must_parse("42")` даёт 42, `must_parse("кот")` паникует.
#[allow(unused_variables)]
pub fn must_parse(text: &str) -> i32 {
    // TODO: match text.parse::<i32>() { Ok(number) => number, Err(_) => panic!(...) }
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_04_tests.rs"]
mod tests;
