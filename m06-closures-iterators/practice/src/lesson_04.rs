//! Задачи урока 6.4. Адаптеры.
//!
//! Проверка из папки `practice`: `cargo test lesson_04`.

/// Задача 1. Длины слов.
///
/// Верните вектор длин слов. Используйте `map`.
///
/// Пример: «кот» и «пёсик» дают `[3, 5]`.
#[allow(unused_variables)]
pub fn lengths(words: &[String]) -> Vec<usize> {
    // TODO: words.iter().map(|word| word.len()) и push в новый вектор
    todo!()
}

/// Задача 2. Только чётные.
///
/// Верните вектор чётных элементов среза. Используйте `filter`.
///
/// Пример: `[1, 2, 3, 4, 5, 6]` даёт `[2, 4, 6]`.
#[allow(unused_variables)]
pub fn evens(values: &[i32]) -> Vec<i32> {
    // TODO: values.iter().filter(|value| *value % 2 == 0)
    todo!()
}

/// Задача 3. Числа из текста.
///
/// Верните все числа, которые встречаются в тексте среди слов.
/// Используйте `filter_map`.
///
/// Пример: «10 кот 20 три 40» даёт `[10, 20, 40]`.
#[allow(unused_variables)]
pub fn parse_numbers(text: &str) -> Vec<i32> {
    // TODO: text.split_whitespace().filter_map(|word| word.parse::<i32>().ok())
    todo!()
}

/// Задача 4. Разбить всё.
///
/// Верните все куски, на которые разделяются строки, в одном векторе.
/// Используйте `flat_map`.
///
/// Пример: строки «1,2» и «3» с разделителем `,` дают `["1", "2", "3"]`.
#[allow(unused_variables)]
pub fn split_all(texts: &[String], separator: char) -> Vec<String> {
    // TODO: texts.iter().flat_map(|text| text.split(separator))
    todo!()
}

/// Задача 5 со звёздочкой. Строки по ключевому слову.
///
/// Верните строки, содержащие ключевое слово, с номерами в виде «номер: строка».
/// Нумерация с единицы.
///
/// Пример: для журнала, где ошибки во второй и четвёртой строках, и слова «ошибка» —
/// `["2: ошибка: диск", "4: ошибка: сеть"]`.
#[allow(unused_variables)]
pub fn lines_with(text: &str, keyword: &str) -> Vec<String> {
    // TODO: lines().enumerate().filter(…).map(…)
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_04_tests.rs"]
mod tests;
