//! Задачи урока 2.6. Строки.
//!
//! Проверка из папки `practice`: `cargo test lesson_06`.

/// Задача 1. Число символов.
///
/// Верните число символов в тексте — не байтов.
///
/// Пример: `char_count("привет")` возвращает 6, а `char_count("")` — 0.
#[allow(unused_variables)]
pub fn char_count(text: &str) -> usize {
    // TODO: верните text.chars().count()
    todo!()
}

/// Задача 2. Крик.
///
/// Верните новую строку: исходный текст заглавными буквами и знак `!`.
///
/// Пример: `shout("тишина")` возвращает «ТИШИНА!».
#[allow(unused_variables)]
pub fn shout(text: &str) -> String {
    // TODO: приведите текст к верхнему регистру и добавьте "!"
    todo!()
}

/// Задача 3. Число слов.
///
/// Текст может содержать лишние пробелы по краям и между словами.
/// Верните число слов.
///
/// Пример: `word_count("Быстрая бурая лиса")` возвращает 3,
/// а `word_count("  много   пробелов  ")` — 2.
#[allow(unused_variables)]
pub fn word_count(text: &str) -> usize {
    // TODO: в цикле `for word in text.split_whitespace()` считайте слова
    todo!()
}

/// Задача 4. Подчёркивания вместо пробелов.
///
/// Соберите новую строку, в которой каждый пробел заменён знаком
/// подчёркивания, а остальные символы скопированы. Метод `replace`
/// использовать нельзя — соберите строку посимвольно.
///
/// Пример: `replace_spaces("кот пёс кит")` возвращает «кот_пёс_кит».
#[allow(unused_variables)]
pub fn replace_spaces(text: &str) -> String {
    // TODO: создайте пустую строку String::new()
    // TODO: в цикле `for character in text.chars()` добавляйте символ методом push:
    // пробел замените на '_', остальные символы копируйте
    todo!()
}

/// Задача 5 со звёздочкой. Число гласных.
///
/// Посчитайте гласные буквы — русские и латинские, заглавные и строчные.
///
/// Пример: `count_vowels("Программирование")` возвращает 7,
/// а `count_vowels("Rust")` — 1.
#[allow(unused_variables)]
pub fn count_vowels(text: &str) -> usize {
    // TODO: приведите текст к нижнему регистру: text.to_lowercase()
    // TODO: создайте строку гласных "аеёиоуыэюяaeiou"
    // TODO: в цикле по символам проверяйте vowels.contains(character)
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_06_tests.rs"]
mod tests;
