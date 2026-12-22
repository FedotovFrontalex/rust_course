//! Задачи урока 2.2. Правила владения.
//!
//! Проверка из папки `practice`: `cargo test lesson_02`.

/// Задача 1. Восклицательный знак.
///
/// Функция получает строку по значению: владение переходит ей.
/// Допишите к строке символ `!` и верните её.
///
/// Пример: `add_exclamation(String::from("Стоп"))` возвращает строку «Стоп!».
#[allow(unused_variables)]
pub fn add_exclamation(text: String) -> String {
    // TODO: объявите параметр с `mut`
    // TODO: допишите '!' методом push
    // TODO: верните строку
    todo!()
}

/// Задача 2. Владелец вернулся.
///
/// Строка `text` передаётся функции `embolden` и после этого недействительна.
/// Верните результат `embolden`.
///
/// Пример: `moved_owner()` возвращает строку «*Владелец*».
#[allow(unused_variables)]
pub fn moved_owner() -> String {
    let text = String::from("Владелец");
    // TODO: передайте `text` функции `embolden` и верните результат
    todo!()
}

/// Оборачивает строку в звёздочки: забирает владение и отдаёт его обратно.
#[allow(dead_code)]
fn embolden(value: String) -> String {
    format!("*{}*", value)
}

/// Задача 3. Две длины.
///
/// Функция получает две строки по значению и больше не отдаёт их.
/// Прежде чем они исчезнут, верните сумму их длин в байтах.
///
/// Пример: `keep_lengths(String::from("аб"), String::from("abc"))` возвращает 7.
#[allow(unused_variables)]
pub fn keep_lengths(a: String, b: String) -> usize {
    // TODO: верните a.len() + b.len()
    todo!()
}

/// Задача 4. Крик и оригинал.
///
/// Верните кортеж из двух строк: исходной и её клона с дописанным символом `!`.
///
/// Пример: `shout_clone(String::from("Привет"))` возвращает («Привет», «Привет!»).
#[allow(unused_variables)]
pub fn shout_clone(text: String) -> (String, String) {
    // TODO: создайте клон строки
    // TODO: допишите к клону '!'
    // TODO: верните (text, клон)
    todo!()
}

/// Задача 5 со звёздочкой. Копия массива.
///
/// Массив чисел имеет типаж `Copy`, поэтому присваивание копирует его.
/// Создайте копию, замените в копии первый элемент нулём и верните кортеж:
/// изменённая копия и первый элемент исходного массива.
///
/// Пример: `first_and_copy([5, 6, 7, 8])` возвращает `([0, 6, 7, 8], 5)`.
#[allow(unused_variables)]
pub fn first_and_copy(values: [i32; 4]) -> ([i32; 4], i32) {
    // TODO: скопируйте массив в переменную `changed`
    // TODO: запишите 0 в `changed[0]`
    // TODO: верните (changed, values[0])
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_02_tests.rs"]
mod tests;
