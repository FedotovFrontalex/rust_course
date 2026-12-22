//! Задачи урока 2.1. Память.
//!
//! Проверка из папки `practice`: `cargo test lesson_01`.

/// Задача 1. Текст в куче.
///
/// Создайте строку `String` с текстом «Куча» и верните её.
///
/// Пример: `text_on_heap()` возвращает строку «Куча».
pub fn text_on_heap() -> String {
    // TODO: создайте строку `String::from("Куча")` и верните её
    todo!()
}

/// Задача 2. Длина и ёмкость.
///
/// Создайте пустую строку командой `String::with_capacity(50)`, допишите
/// к ней текст «мир» и верните кортеж из длины и ёмкости строки.
///
/// Пример: `len_and_capacity()` возвращает `(6, 50)`.
pub fn len_and_capacity() -> (usize, usize) {
    // TODO: создайте строку с ёмкостью 50
    // TODO: допишите «мир» методом push_str
    // TODO: верните (text.len(), text.capacity())
    todo!()
}

/// Задача 3. Счётчик в области видимости.
///
/// Две внутренние области видимости прибавляют к счётчику своё значение.
/// Верните итоговую сумму.
///
/// Пример: `scoped_counter()` возвращает 15.
pub fn scoped_counter() -> i32 {
    let mut score = 0;
    {
        let bonus = 5;
        score = score + bonus;
    }
    {
        let bonus = 10;
        score = score + bonus;
    }
    // TODO: переменных `bonus` здесь уже нет, а `score` хранит сумму.
    // Верните score.
    todo!()
}

/// Задача 4 со звёздочкой. Байты и символы.
///
/// Создайте две строки — `abc` и `абв`: в каждой три буквы.
/// Верните кортеж из их длин в байтах.
///
/// Пример: `size_report()` возвращает `(3, 6)`.
pub fn size_report() -> (usize, usize) {
    // TODO: создайте строку `String::from("abc")` и строку `String::from("абв")`
    // TODO: верните (first.len(), second.len())
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_01_tests.rs"]
mod tests;
