//! Задачи урока 3.6. Юнит-тесты.
//!
//! Проверка из папки `practice`: `cargo test lesson_06`.
//!
//! Задачи 1–3: тесты уже написаны в `lesson_06_tests.rs`, а функции
//! содержат ошибки. Найдите ошибки, пока тесты не станут зелёными.
//! Задачи 4–5: функции верны. Напишите для них тесты в `lesson_06_tasks.rs`.

/// Задача 1. Чётное ли число. В функции есть ошибка.
pub fn is_even(number: i32) -> bool {
    number % 2 == 1
}

/// Задача 2. Среднее двух чисел. В функции есть ошибка.
pub fn average(first: i32, second: i32) -> i32 {
    first + second / 2
}

/// Задача 3. Ограничение диапазоном. В функции есть ошибка.
pub fn clamp(value: i32, low: i32, high: i32) -> i32 {
    if value < low {
        high
    } else if value > high {
        low
    } else {
        value
    }
}

/// Задача 4. Начинается ли текст с гласной. Функция верна — напишите тесты.
pub fn starts_with_vowel(text: &str) -> bool {
    match text.chars().next() {
        Some(character) => matches!(
            character,
            'а' | 'е' | 'и' | 'о' | 'у' | 'ы' | 'э' | 'ю' | 'я'
                | 'a' | 'e' | 'i' | 'o' | 'u'
        ),
        None => false,
    }
}

/// Задача 5 со звёздочкой. Високосный ли год. Функция верна — напишите тесты.
pub fn is_leap_year(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_06_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "lesson_06_tasks.rs"]
mod student;
