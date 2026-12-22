//! Эталонные решения задач урока 2.1.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_01`.

/// Задача 1.
pub fn text_on_heap() -> String {
    String::from("Куча")
}

/// Задача 2.
pub fn len_and_capacity() -> (usize, usize) {
    let mut text = String::with_capacity(50);
    text.push_str("мир");
    (text.len(), text.capacity())
}

/// Задача 3.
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
    score
}

/// Задача 4.
pub fn size_report() -> (usize, usize) {
    let latin = String::from("abc");
    let cyrillic = String::from("абв");
    (latin.len(), cyrillic.len())
}

#[cfg(test)]
#[path = "../lesson_01_tests.rs"]
mod tests;
