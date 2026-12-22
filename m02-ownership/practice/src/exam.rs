//! Практические задачи экзамена по модулю 2.
//!
//! Проверка из папки `practice`: `cargo test exam`.

/// Задача 1. Крик и подсчёт.
///
/// Функция получает строку по значению. Верните кортеж: исходный текст
/// заглавными буквами и число символов в нём.
///
/// Пример: `shout_and_count(String::from("кот"))` возвращает («КОТ», 3).
#[allow(unused_variables)]
pub fn shout_and_count(text: String) -> (String, usize) {
    // TODO: решите задачу
    todo!()
}

/// Задача 2. Первое слово с началом.
///
/// Верните первое слово текста, которое начинается с `prefix`.
/// Если такого слова нет, верните пустую строку.
///
/// Пример: `first_word_with("программа на Rust", "про")` возвращает «программа»,
/// а `first_word_with("кот пёс", "слон")` — пустую строку.
#[allow(unused_variables)]
pub fn first_word_with<'a>(text: &'a str, prefix: &str) -> &'a str {
    // TODO: решите задачу
    todo!()
}

/// Задача 3. Число символов.
///
/// Посчитайте, сколько раз символ встречается в тексте. Регистр важен.
///
/// Пример: `count_char("молоко", 'о')` возвращает 3.
#[allow(unused_variables)]
pub fn count_char(text: &str, character: char) -> usize {
    // TODO: решите задачу
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
