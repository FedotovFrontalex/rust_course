//! Задачи урока 4.2. `HashMap` и `HashSet`.
//!
//! Проверка из папки `practice`: `cargo test lesson_02`.

use std::collections::{HashMap, HashSet};

/// Задача 1. Из пар в отображение.
///
/// Постройте `HashMap<String, i32>` из среза пар «имя — число».
///
/// Пример: для пар («Анна», 20) и («Борис», 22) поиск по имени «Борис» даёт 22.
#[allow(unused_variables)]
pub fn from_pairs(pairs: &[(&str, i32)]) -> HashMap<String, i32> {
    // TODO: let mut map = HashMap::new();
    // TODO: в цикле `for &(name, value) in pairs` вставьте каждую пару
    todo!()
}

/// Задача 2. Уникальные слова.
///
/// Верните `HashSet<String>` из различных слов текста.
///
/// Пример: для текста «кот пёс кот кот кит» множество содержит три слова.
#[allow(unused_variables)]
pub fn unique_words(text: &str) -> HashSet<String> {
    // TODO: в цикле по словам вставьте word.to_string() в множество
    todo!()
}

/// Задача 3. Возраст по имени.
///
/// Верните копию возраста или `None`, если имени нет.
///
/// Пример: для «Анны» с возрастом 20 функция возвращает `Some(20)`.
#[allow(unused_variables)]
pub fn age_of(ages: &HashMap<String, u8>, name: &str) -> Option<u8> {
    // TODO: match ages.get(name) { Some(age) => Some(*age), None => None }
    todo!()
}

/// Задача 4. Счётчик.
///
/// Увеличьте счётчик ключа на единицу; если ключа ещё нет,
/// он начинается с единицы.
///
/// Пример: после двух вызовов с ключом «кот» значение равно 2.
#[allow(unused_variables)]
pub fn bump(counts: &mut HashMap<String, i32>, key: &str) {
    // TODO: let count = counts.entry(String::from(key)).or_insert(0);
    // TODO: *count += 1
}

/// Задача 5 со звёздочкой. Общие элементы.
///
/// Верните новое множество из элементов, которые есть в обоих множествах.
///
/// Пример: для `{1, 2, 3}` и `{2, 3, 4}` результат — `{2, 3}`.
#[allow(unused_variables)]
pub fn common(first: &HashSet<i32>, second: &HashSet<i32>) -> HashSet<i32> {
    // TODO: переберите первое множество и добавьте общие элементы в новое
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_02_tests.rs"]
mod tests;
