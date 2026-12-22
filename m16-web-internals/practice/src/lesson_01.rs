//! Задачи урока 16.1. «HTTP изнутри».
//!
//! Проверка из папки `practice`: `cargo test lesson_01`.
//!
//! Разбор сообщений HTTP/1.1 стандартной библиотекой: строка запроса, заголовки,
//! длина тела, кодирование chunked и рамка сообщения. Задача 5 — со звёздочкой.

/// Почему строка запроса не разобралась (задача 1).
#[derive(Debug, PartialEq)]
pub enum LineError {
    /// Части меньше трёх.
    TooFewParts,
    /// Части больше трёх.
    TooManyParts,
    /// Версия не начинается с `HTTP/1.`.
    BadVersion(String),
}

/// Почему длина тела не определена (задача 3).
#[derive(Debug, PartialEq)]
pub enum LengthError {
    /// Значение заголовка не число.
    NotNumber(String),
    /// Несколько заголовков с разными числами.
    Conflict,
}

/// Почему тело из кусков не собралось (задача 4).
#[derive(Debug, PartialEq)]
pub enum ChunkError {
    /// Нет строки с размером.
    NoSize,
    /// Размер не шестнадцатеричное число.
    BadSize(String),
    /// Кусок короче, чем обещал размер.
    Truncated,
    /// После данных нет `\r\n`.
    NoSeparator,
}

/// Почему из буфера не досталось полного сообщения (задача 5).
#[derive(Debug, PartialEq)]
pub enum FrameError {
    /// Нет даже границы между заголовками и телом.
    Incomplete,
    /// `Content-Length` не разобрался.
    BadLength,
    /// Тело короче объявленного.
    Short,
}

/// Задача 1. Разбирает строку запроса на метод, цель и версию.
#[allow(unused_variables)]
pub fn parse_request_line(line: &str) -> Result<(&str, &str, &str), LineError> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Находит заголовок без учёта регистра.
#[allow(unused_variables)]
pub fn header_value(head: &str, name: &str) -> Option<String> {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Длина тела по заголовку `Content-Length`.
#[allow(unused_variables)]
pub fn content_length(head: &str) -> Result<Option<usize>, LengthError> {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 3. Говорит, запрещено ли тело у кода состояния.
#[allow(unused_variables)]
pub fn cannot_have_body(status: u16) -> bool {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Собирает тело, переданное кусками.
#[allow(unused_variables)]
pub fn decode_chunked(input: &str) -> Result<String, ChunkError> {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Достаёт первое полное сообщение из буфера.
#[allow(unused_variables)]
pub fn next_message(buffer: &str) -> Result<(&str, &str), FrameError> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_01_tests.rs"]
mod tests;
