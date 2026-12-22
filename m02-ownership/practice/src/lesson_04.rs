//! Задачи урока 2.4. Срезы.
//!
//! Проверка из папки `practice`: `cargo test lesson_04`.

/// Задача 1. Положительные числа.
///
/// Функция получает срез чисел. Верните, сколько из них больше нуля.
///
/// Пример: для среза `[-1, 2, 0, 5]` функция возвращает 2.
#[allow(unused_variables)]
pub fn count_positive(values: &[i32]) -> usize {
    // TODO: в цикле `for &value in values` считайте значения больше нуля
    todo!()
}

/// Задача 2. Без первого.
///
/// Функция получает срез чисел. Верните срез из всех элементов, кроме первого.
/// Если элементов нет, верните пустой срез.
///
/// Пример: для среза `[1, 2, 3]` функция возвращает срез `[2, 3]`.
#[allow(unused_variables)]
pub fn tail(values: &[i32]) -> &[i32] {
    // TODO: если срез пуст, верните values
    // TODO: иначе верните &values[1..]
    todo!()
}

/// Задача 3. Начинается ли текст с hello.
///
/// Верните `true`, если первые пять байтов текста — слово `hello`.
///
/// Пример: `starts_with_hello("hello world")` возвращает `true`,
/// а `starts_with_hello("привет")` — `false`.
#[allow(unused_variables)]
pub fn starts_with_hello(text: &str) -> bool {
    // TODO: если длина текста меньше 5, верните false
    // TODO: сравните &text[..5] со строкой "hello"
    todo!()
}

/// Задача 4. Часть текста.
///
/// Функция получает текст и два числа: начало и конец диапазона в байтах.
/// Верните срез от `start` до `end` не включая.
///
/// Пример: для текста «Привет, мир» вызов с числами 14 и 20 возвращает «мир».
#[allow(unused_variables)]
pub fn middle_part(text: &str, start: usize, end: usize) -> &str {
    // TODO: верните &text[start..end]
    todo!()
}

/// Задача 5 со звёздочкой. Самое длинное слово.
///
/// Верните слово предложения с наибольшим числом символов.
/// Если подходящих слов несколько, верните первое из них.
///
/// Пример: `longest_word("кот пёс бегемот")` возвращает «бегемот».
#[allow(unused_variables)]
pub fn longest_word(sentence: &str) -> &str {
    // TODO: создайте переменную longest, равную ""
    // TODO: в цикле `for word in sentence.split_whitespace()` заменяйте её,
    // если слово длиннее
    // TODO: верните longest
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_04_tests.rs"]
mod tests;
