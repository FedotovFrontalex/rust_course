//! Эталонные решения задач урока 9.2.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_02`.

/// Задача 1. Срок сокращает компилятор: `'static` живёт не меньше `'a`.
pub fn as_shorter<'a>(text: &'static str) -> &'a str {
    text
}

/// Задача 2. `'static` сокращается до `'a` при передаче аргумента.
pub fn add_static<'a>(list: &mut Vec<&'a str>, item: &'static str) {
    list.push(item);
}

/// Задача 2. При равной длине остаётся первый элемент.
pub fn shortest<'a>(list: &[&'a str]) -> Option<&'a str> {
    let mut best: Option<&'a str> = None;
    for item in list.iter() {
        let shorter = match best {
            Some(current) => item.len() < current.len(),
            None => true,
        };
        if shorter {
            best = Some(*item);
        }
    }
    best
}

/// Готовая функция к задаче 3: применяет счётчик для вечных строк.
pub fn measure(counter: fn(&'static str) -> usize) -> usize {
    counter("кот пёс")
}

/// Задача 3. Функция любого срока годится и для вечных строк.
pub fn count_chars(text: &str) -> usize {
    text.chars().count()
}

/// Задача 4. У слота и у значения один срок: `&mut T` инвариантен по `T`.
pub fn replace<'a>(slot: &mut &'a str, value: &'a str) {
    *slot = value;
}

/// Задача 4. У владеющей строки нет времени жизни — нет и инвариантности.
pub fn replace_in(text: &mut String, value: &str) {
    text.clear();
    text.push_str(value);
}

/// Задача 5 со звёздочкой. `Vec<T>` ковариантен по `T`.
pub fn shorten_all<'a>(words: Vec<&'static str>) -> Vec<&'a str> {
    words
}

#[cfg(test)]
#[path = "../lesson_02_tests.rs"]
mod tests;
