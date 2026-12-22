//! Задачи урока 6.3. Итераторы.
//!
//! Проверка из папки `practice`: `cargo test lesson_03`.

/// Задача 1. Сумма через итератор.
///
/// Верните сумму элементов среза, используя `values.iter()` и цикл `for`.
///
/// Пример: `sum_all(&[1, 2, 3])` даёт 6.
#[allow(unused_variables)]
pub fn sum_all(values: &[i32]) -> i32 {
    // TODO: for value in values.iter() { total += value; }
    todo!()
}

/// Задача 2. Удвоение на месте.
///
/// Удвойте каждый элемент изменяемого среза.
///
/// Пример: `[1, 2, 3]` превращается в `[2, 4, 6]`.
#[allow(unused_variables)]
pub fn double_all(values: &mut [i32]) {
    // TODO: for value in values.iter_mut() { *value *= 2; }
    todo!()
}

/// Задача 3. Подсчёт слов.
///
/// Посчитайте слова в тексте.
///
/// Пример: «кот пёс бык» — 3 слова.
#[allow(unused_variables)]
pub fn count_words(text: &str) -> usize {
    // TODO: for _word in text.split_whitespace() { count += 1; }
    todo!()
}

/// Задача 4. Самая длинная строка.
///
/// Верните самую длинную строку текста; для пустого текста — `None`.
/// При равной длине берётся первая встреченная.
///
/// Пример: для текста «кот», «бегемот», «пёс» по строкам — `Some("бегемот")`.
#[allow(unused_variables)]
pub fn longest_line(text: &str) -> Option<String> {
    // TODO: Option<&str> для лучшей строки; сравнение длин; map(|line| line.to_string())
    todo!()
}

/// Задача 5 со звёздочкой. До стоп-значения.
///
/// Посчитайте элементы итератора до первого элемента, равного `stop`.
/// Если его нет — посчитайте все элементы. Нужны `while let` и `next`.
///
/// Пример: для `[1, 2, 3, 2, 1]` и `stop`, равного 2, результат — 1.
#[allow(unused_variables, unused_mut)]
pub fn count_until(mut items: impl Iterator<Item = i32>, stop: i32) -> usize {
    // TODO: while let Some(value) = items.next() { … }
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_03_tests.rs"]
mod tests;
