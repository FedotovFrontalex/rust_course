//! Задачи урока 10.4. Тестирование свойств.
//!
//! Проверка из папки `practice`: `cargo test lesson_04`.

/// Задача 1. Шифр Цезаря: латинские буквы сдвигаются по кругу вперёд,
/// регистр сохраняется, остальные символы не меняются.
///
/// Пример: `shift("Ab z!", 3)` даёт `"De c!"`.
#[allow(unused_variables)]
pub fn shift(text: &str, shift: u8) -> String {
    // TODO: решите задачу 1
    todo!()
}

/// Задача 2. Добавляет значение в конец, если его нет; `true`, если добавлено.
#[allow(unused_variables)]
pub fn add_unique(values: &mut Vec<u32>, value: u32) -> bool {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. Элемент с индексом `длина / 2`; для пустого списка — `None`.
///
/// Пример: для `[1, 3, 5, 7]` — `Some(5)`.
#[allow(unused_variables)]
pub fn middle_value(sorted: &[i32]) -> Option<i32> {
    // TODO: решите задачу 3
    todo!()
}

/// Задача 4. Пробелы превращаются в дефисы, буквы — в нижний регистр.
///
/// Пример: `slugify("Rust для начинающих")` даёт `"rust-для-начинающих"`.
#[allow(unused_variables)]
pub fn slugify(title: &str) -> String {
    // TODO: решите задачу 4
    todo!()
}

/// Задача 5 со звёздочкой. Кодирует повторы: `aaabb` становится `3a2b`.
///
/// Текст состоит из маленьких латинских букв.
#[allow(unused_variables)]
pub fn rle_encode(text: &str) -> String {
    // TODO: решите задачу 5
    todo!()
}

/// Задача 5 со звёздочкой. Раскодирует запись `rle_encode`; `None`, если
/// запись неправильная: буква без числа, число без буквы, нулевое число.
///
/// Пример: `3a2b` даёт `Some("aaabb")`, `a` и `10` дают `None`.
#[allow(unused_variables)]
pub fn rle_decode(text: &str) -> Option<String> {
    // TODO: решите задачу 5
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_04_tests.rs"]
mod tests;
