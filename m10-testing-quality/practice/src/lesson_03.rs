//! Задачи урока 10.3. Изоляция зависимостей.
//!
//! Проверка из папки `practice`: `cargo test lesson_03`.

#[cfg(test)]
use mockall::automock;
use std::path::Path;

/// Отправка уведомлений.
#[cfg_attr(test, automock)]
pub trait Notifier {
    /// Отправляет текст на адрес; `Err` — с причиной отказа.
    fn send(&self, address: &str, text: &str) -> Result<(), String>;
}

/// Календарь праздников.
#[cfg_attr(test, automock)]
pub trait Calendar {
    fn is_holiday(&self, day: u32) -> bool;
}

/// Задача 1. Отправляет текст на каждый адрес и считает успешные отправки.
///
/// Пример: если из трёх адресов один отвечает ошибкой, результат — 2.
#[allow(unused_variables)]
pub fn delivered(notifier: &dyn Notifier, addresses: &[&str], text: &str) -> usize {
    // TODO: решите задачу 1
    todo!()
}

/// Задача 2. Отправляет по порядку и останавливается на первом отказе,
/// возвращая его причину; без отказов — `Ok` с числом отправленных.
#[allow(unused_variables)]
pub fn notify_until_failure(
    notifier: &dyn Notifier,
    addresses: &[&str],
    text: &str,
) -> Result<usize, String> {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. Оставляет только дни, которые не праздники.
#[allow(unused_variables)]
pub fn working_days(calendar: &dyn Calendar, days: &[u32]) -> Vec<u32> {
    // TODO: решите задачу 3
    todo!()
}

/// Задача 4. Первый день начиная с `from` включительно, который не праздник.
///
/// Такой день гарантированно найдётся в пределах недели.
#[allow(unused_variables)]
pub fn first_working_day(calendar: &dyn Calendar, from: u32) -> u32 {
    // TODO: решите задачу 4
    todo!()
}

/// Задача 5 со звёздочкой. Склеивает файлы `names` из папки `dir`
/// в файл `output` и возвращает число склеенных файлов.
///
/// Если хоть один файл не читается — `Err`.
#[allow(unused_variables)]
pub fn merge_files(dir: &Path, names: &[&str], output: &str) -> std::io::Result<usize> {
    // TODO: решите задачу 5
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_03_tests.rs"]
mod tests;
