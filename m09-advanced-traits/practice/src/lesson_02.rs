//! Задачи урока 9.2. Вариантность.
//!
//! Проверка из папки `practice`: `cargo test lesson_02`.

/// Задача 1. Возвращает вечную строку с более коротким сроком.
///
/// Пример: `as_shorter("кот пёс")` даёт «кот пёс».
#[allow(unused_variables)]
pub fn as_shorter<'a>(text: &'static str) -> &'a str {
    // TODO: решите задачу
    todo!()
}

/// Задача 2. Добавляет вечную строку в список элементов со сроком `'a`.
#[allow(unused_variables)]
pub fn add_static<'a>(list: &mut Vec<&'a str>, item: &'static str) {
    // TODO: решите задачу
    todo!()
}

/// Задача 2. Самый короткий элемент списка; пусто — `None`.
///
/// Пример: из «лошадка», «кот», «пёсик» выбирается «кот».
#[allow(unused_variables)]
pub fn shortest<'a>(list: &[&'a str]) -> Option<&'a str> {
    // TODO: решите задачу
    todo!()
}

/// Готовая функция к задаче 3: применяет счётчик для вечных строк.
pub fn measure(counter: fn(&'static str) -> usize) -> usize {
    counter("кот пёс")
}

/// Задача 3. Число символов в строке любого срока.
///
/// Пример: «кот пёс» даёт 7.
#[allow(unused_variables)]
pub fn count_chars(text: &str) -> usize {
    // TODO: решите задачу
    todo!()
}

/// Задача 4. Записывает новое значение в слот — переменную со ссылкой на строку.
#[allow(unused_variables)]
pub fn replace<'a>(slot: &mut &'a str, value: &'a str) {
    // TODO: решите задачу
    todo!()
}

/// Задача 4. То же самое для владеющей строки.
#[allow(unused_variables)]
pub fn replace_in(text: &mut String, value: &str) {
    // TODO: решите задачу
    todo!()
}

/// Задача 5 со звёздочкой. Возвращает вектор вечных строк с более коротким
/// сроком элементов.
///
/// Пример: `shorten_all(vec!["кот", "пёс"])` даёт `["кот", "пёс"]`.
#[allow(unused_variables)]
pub fn shorten_all<'a>(words: Vec<&'static str>) -> Vec<&'a str> {
    // TODO: решите задачу
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_02_tests.rs"]
mod tests;
