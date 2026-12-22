//! Задачи урока 16.3. «От потоков к событиям».
//!
//! Проверка из папки `practice`: `cargo test lesson_03`.
//!
//! Маски интереса, правило дочитывания и решения событийного цикла. Сокеты
//! в тестах не открываются. Задача 5 — со звёздочкой.

use mio::Interest;

/// Почему маску интереса не удалось собрать (задача 1).
#[derive(Debug, PartialEq)]
pub enum InterestError {
    /// Ни одной готовности не выбрано.
    Empty,
}

/// Что делать после чтения (задача 5).
#[derive(Debug, PartialEq)]
pub enum Action {
    /// Готовность не исчерпана — читать ещё.
    Continue,
    /// Готовность исчерпана — вернуться в `poll`.
    Stop,
    /// Соединение умерло.
    Fail,
}

/// Задача 1. Собирает маску интереса из двух готовностей.
#[allow(unused_variables)]
pub fn interest(read: bool, write: bool) -> Result<Interest, InterestError> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Меняет чтение на запись и наоборот; обе — остаются обе.
#[allow(unused_variables)]
pub fn flip(interest: Interest) -> Interest {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Имитация правила «дочитывать до `WouldBlock`».
#[allow(unused_variables)]
pub fn drain(buffer: &mut Vec<u8>, reads: &[std::io::Result<&[u8]>]) -> std::io::Result<usize> {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Интерес соединения по числу неотправленных байтов.
#[allow(unused_variables)]
pub fn needed_interest(pending: usize) -> Interest {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Решение цикла чтения по результату.
#[allow(unused_variables)]
pub fn action_for(result: &std::io::Result<usize>) -> Action {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_03_tests.rs"]
mod tests;
