//! Задачи урока 10.5. Бенчмарки.
//!
//! Проверка правильности из папки `practice`: `cargo test lesson_05`.
//! Замеры из той же папки: `cargo bench`.

use std::collections::BTreeMap;

/// Эталон к задаче 1: сумма квадратов циклом.
pub fn sum_squares_loop(n: u64) -> u64 {
    (1..=n).map(|k| k * k).sum()
}

/// Задача 1. Сумма квадратов от 1 до `n` по формуле `n(n + 1)(2n + 1) / 6`.
///
/// Пример: `sum_squares(100)` даёт 338350.
#[allow(unused_variables)]
pub fn sum_squares(n: u64) -> u64 {
    // TODO: решите задачу 1
    todo!()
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

/// Задача 2. Частоты слов: слова разделены пробелами, пустые слова не считаются;
/// одно обращение к таблице на слово — через `entry`.
#[allow(unused_variables)]
pub fn word_frequencies(text: &str) -> BTreeMap<String, usize> {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. Объединяет строки через перевод строки, перед каждой — `width`
/// пробелов; один `String` с заранее заданной ёмкостью.
///
/// Пример: для «первая» и «вторая» при `width == 2` — `"  первая\n  вторая"`.
#[allow(unused_variables)]
pub fn indent(lines: &[String], width: usize) -> String {
    // TODO: решите задачу 3
    todo!()
}

/// Эталон к задаче 4: наивная рекурсия — время растёт экспоненциально.
pub fn fibonacci_recursive(n: u64) -> u64 {
    match n {
        0 => 1,
        1 => 1,
        n => fibonacci_recursive(n - 1) + fibonacci_recursive(n - 2),
    }
}

/// Задача 4. Число Фибоначчи без рекурсии: `fibonacci(0)` и `fibonacci(1)`
/// равны 1, дальше — сумма двух предыдущих. Считается, что `n` не больше 92.
///
/// Пример: `fibonacci(10)` даёт 89.
#[allow(unused_variables)]
pub fn fibonacci(n: u64) -> u64 {
    // TODO: решите задачу 4
    todo!()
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

/// Задача 5 со звёздочкой. Число непересекающихся вхождений `needle`
/// в `haystack` одним проходом `match_indices`; пустая игла даёт 0.
///
/// Пример: «абракадабра» и «а» дают 5, «aaa» и «aa» дают 1.
#[allow(unused_variables)]
pub fn count_substrings(haystack: &str, needle: &str) -> usize {
    // TODO: решите задачу 5
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_05_tests.rs"]
mod tests;
