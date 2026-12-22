//! Эталонные решения задач урока 16.3. «От потоков к событиям».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_03`.

use std::io::ErrorKind;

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
pub fn interest(read: bool, write: bool) -> Result<Interest, InterestError> {
    match (read, write) {
        (true, true) => Ok(Interest::READABLE.add(Interest::WRITABLE)),
        (true, false) => Ok(Interest::READABLE),
        (false, true) => Ok(Interest::WRITABLE),
        (false, false) => Err(InterestError::Empty),
    }
}

/// Задача 2. Меняет чтение на запись и наоборот; обе — остаются обе.
pub fn flip(interest: Interest) -> Interest {
    match (interest.is_readable(), interest.is_writable()) {
        (true, true) => Interest::READABLE.add(Interest::WRITABLE),
        (true, false) => Interest::WRITABLE,
        _ => Interest::READABLE,
    }
}

/// Задача 3. Имитация правила «дочитывать до `WouldBlock`».
pub fn drain(buffer: &mut Vec<u8>, reads: &[std::io::Result<&[u8]>]) -> std::io::Result<usize> {
    let mut total = 0;
    for read in reads {
        match read {
            Ok(chunk) => {
                buffer.extend_from_slice(chunk);
                total += chunk.len();
            }
            Err(error) if error.kind() == ErrorKind::WouldBlock => return Ok(total),
            Err(error) => return Err(std::io::Error::new(error.kind(), error.to_string())),
        }
    }
    Ok(total)
}

/// Задача 4. Интерес соединения по числу неотправленных байтов.
pub fn needed_interest(pending: usize) -> Interest {
    if pending > 0 {
        Interest::READABLE.add(Interest::WRITABLE)
    } else {
        Interest::READABLE
    }
}

/// Задача 5 со звёздочкой. Решение цикла чтения по результату.
pub fn action_for(result: &std::io::Result<usize>) -> Action {
    match result {
        Ok(0) => Action::Stop,
        Ok(_) => Action::Continue,
        Err(error) if error.kind() == ErrorKind::WouldBlock => Action::Stop,
        Err(_) => Action::Fail,
    }
}

#[cfg(test)]
#[path = "../lesson_03_tests.rs"]
mod tests;
