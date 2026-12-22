//! Практические задачи экзамена по модулю 4.
//!
//! Проверка из папки `practice`: `cargo test exam`.

use std::collections::HashMap;

/// Задача 1. Без повторов: каждое число среза по одному разу,
/// в порядке первого появления.
///
/// Пример: для `[3, 1, 3, 2, 1]` результат — `[3, 1, 2]`.
#[allow(unused_variables)]
pub fn unique_in_order(values: &[i32]) -> Vec<i32> {
    // TODO: решите задачу
    todo!()
}

/// Телефонная книга: имя — номер телефона.
#[allow(dead_code)]
pub struct PhoneBook {
    entries: HashMap<String, String>,
}

impl PhoneBook {
    /// Создаёт пустую книгу.
    pub fn new() -> Self {
        // TODO: решите задачу
        todo!()
    }

    /// Задача 2. Добавляет запись. Возвращает `false`, если имя уже есть.
    #[allow(unused_variables)]
    pub fn add(&mut self, name: String, phone: String) -> bool {
        // TODO: решите задачу
        todo!()
    }

    /// Задача 2. Номер по имени или `None`.
    pub fn lookup(&self, name: &str) -> Option<&str> {
        // TODO: решите задачу
        todo!()
    }

    /// Задача 2. Удаляет запись. Возвращает `false`, если имени не было.
    pub fn remove(&mut self, name: &str) -> bool {
        // TODO: решите задачу
        todo!()
    }
}

/// Задача 3. Сумма чисел из текста.
///
/// Каждая непустая строка — целое число. Не число — `Err` со строкой
/// «строка N — не число».
///
/// Пример: текст из строк «10», пустой и «20» даёт `Ok(30)`.
#[allow(unused_variables)]
pub fn sum_lines(text: &str) -> Result<i32, String> {
    // TODO: решите задачу
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
