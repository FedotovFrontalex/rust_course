//! Задачи урока 2.8. Приёмы владения.
//!
//! Проверка из папки `practice`: `cargo test lesson_08`.

/// Задача 1. Забрать и вернуть.
///
/// Функция получает строку по значению и становится её владельцем.
/// Верните новую строку без крайних пробелов.
///
/// Пример: `own_and_trim(String::from("  кот  "))` возвращает «кот».
#[allow(unused_variables)]
pub fn own_and_trim(text: String) -> String {
    // TODO: text.trim() даёт &str без крайних пробелов; превратите его в String
    todo!()
}

/// Задача 2. Обмен.
///
/// Поменяйте значения двух строк местами.
///
/// Пример: после вызова для строк «кот» и «пёс» первая содержит «пёс»,
/// а вторая — «кот».
#[allow(unused_variables)]
pub fn swap_values(a: &mut String, b: &mut String) {
    // TODO: std::mem::swap(a, b)
}

/// Задача 3. Забрать и заменить.
///
/// Верните содержимое строки, а на его месте оставьте строку «пусто».
///
/// Пример: для строки «черновик» функция возвращает «черновик»,
/// а сама строка содержит «пусто».
#[allow(unused_variables)]
pub fn take_and_replace(text: &mut String) -> String {
    // TODO: std::mem::replace(text, String::from("пусто"))
    todo!()
}

/// Задача 4. Изменить и отчитаться.
///
/// Допишите суффикс к строке и верните её новую длину в байтах.
///
/// Пример: для строки «кот» и суффикса «-пёс» строка становится «кот-пёс»,
/// а функция возвращает 13.
#[allow(unused_variables)]
pub fn append_with_length(text: &mut String, suffix: &str) -> usize {
    // TODO: допишите suffix методом push_str
    // TODO: верните text.len()
    todo!()
}

/// Задача 5 со звёздочкой. Соединение с запасом.
///
/// Соедините слова через пробел в одну новую строку.
///
/// Пример: `merge(&["кот", "пёс", "кит"])` возвращает «кот пёс кит»,
/// а `merge(&[])` — пустую строку.
#[allow(unused_variables)]
pub fn merge(words: &[&str]) -> String {
    // TODO: посчитайте размер: сумма word.len() плюс 1 на каждый пробел
    // TODO: создайте строку String::with_capacity(size)
    // TODO: дописывайте слова через push_str, разделяя их пробелом
    // TODO: верните строку
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_08_tests.rs"]
mod tests;
