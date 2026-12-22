//! Эталонные решения задач урока 10.5.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_05`.

use std::collections::BTreeMap;

/// Эталон к задаче 1: сумма квадратов циклом.
pub fn sum_squares_loop(n: u64) -> u64 {
    (1..=n).map(|k| k * k).sum()
}

/// Задача 1. Одно выражение вместо миллиона умножений.
pub fn sum_squares(n: u64) -> u64 {
    n * (n + 1) * (2 * n + 1) / 6
}

/// Эталон к задаче 2: частоты слов через `contains_key` и две выборки.
pub fn word_frequencies_naive(text: &str) -> BTreeMap<String, usize> {
    let mut frequencies = BTreeMap::new();
    for word in text.split(' ').filter(|word| !word.is_empty()) {
        if frequencies.contains_key(word) {
            *frequencies.get_mut(word).expect("ключ уже есть") += 1;
        } else {
            frequencies.insert(String::from(word), 1);
        }
    }
    frequencies
}

/// Задача 2. `entry` ищет ключ один раз и сразу даёт место для изменения.
pub fn word_frequencies(text: &str) -> BTreeMap<String, usize> {
    let mut frequencies = BTreeMap::new();
    for word in text.split(' ').filter(|word| !word.is_empty()) {
        *frequencies.entry(String::from(word)).or_insert(0) += 1;
    }
    frequencies
}

/// Задача 3. Ёмкость считается заранее, поэтому строка растёт один раз.
pub fn indent(lines: &[String], width: usize) -> String {
    let text_length: usize = lines.iter().map(String::len).sum();
    let gaps = lines.len().saturating_sub(1);
    let mut text = String::with_capacity(text_length + lines.len() * width + gaps);
    for (index, line) in lines.iter().enumerate() {
        if index > 0 {
            text.push('\n');
        }
        for _ in 0..width {
            text.push(' ');
        }
        text.push_str(line);
    }
    text
}

/// Эталон к задаче 4: наивная рекурсия — время растёт экспоненциально.
pub fn fibonacci_recursive(n: u64) -> u64 {
    match n {
        0 => 1,
        1 => 1,
        n => fibonacci_recursive(n - 1) + fibonacci_recursive(n - 2),
    }
}

/// Задача 4. Два последних числа вместо дерева вызовов.
pub fn fibonacci(n: u64) -> u64 {
    let mut previous = 1_u64;
    let mut current = 1_u64;
    for _ in 1..n {
        let next = previous + current;
        previous = current;
        current = next;
    }
    current
}

/// Эталон к задаче 5: после каждого найденного вхождения поиск начинается заново.
pub fn count_substrings_naive(haystack: &str, needle: &str) -> usize {
    if needle.is_empty() {
        return 0;
    }
    let mut count = 0;
    let mut rest = haystack;
    while let Some(index) = rest.find(needle) {
        count += 1;
        rest = &rest[index + needle.len()..];
    }
    count
}

/// Задача 5 со звёздочкой. Один проход по тексту; пустая игла отбрасывается,
/// потому что иначе входила бы между каждой парой символов.
pub fn count_substrings(haystack: &str, needle: &str) -> usize {
    if needle.is_empty() {
        return 0;
    }
    haystack.match_indices(needle).count()
}

#[cfg(test)]
#[path = "../lesson_05_tests.rs"]
mod tests;
