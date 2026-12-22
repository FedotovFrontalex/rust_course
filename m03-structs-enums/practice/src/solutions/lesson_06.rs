//! Эталонные решения задач урока 3.6.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_06`.
//!
//! Здесь исправлены функции задач 1–3. Тесты к задачам 4–5 — ваши,
//! в файле `lesson_06_tasks.rs`; эталонные приведены в модуле `reference`.

/// Задача 1.
pub fn is_even(number: i32) -> bool {
    number % 2 == 0
}

/// Задача 2.
pub fn average(first: i32, second: i32) -> i32 {
    (first + second) / 2
}

/// Задача 3.
pub fn clamp(value: i32, low: i32, high: i32) -> i32 {
    if value < low {
        low
    } else if value > high {
        high
    } else {
        value
    }
}

/// Задача 4.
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

/// Задача 5.
pub fn is_leap_year(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

#[cfg(test)]
#[path = "../lesson_06_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../lesson_06_tasks.rs"]
mod student;

#[cfg(test)]
mod reference {
    use super::*;

    #[test]
    fn starts_with_vowel_checks_first_character() {
        assert!(starts_with_vowel("утро"));
        assert!(starts_with_vowel("engine"));
        assert!(!starts_with_vowel("кот"));
        assert!(!starts_with_vowel(""));
    }

    #[test]
    fn is_leap_year_follows_gregorian_rules() {
        assert!(is_leap_year(2024));
        assert!(!is_leap_year(2023));
        assert!(!is_leap_year(1900));
        assert!(is_leap_year(2000));
    }
}
