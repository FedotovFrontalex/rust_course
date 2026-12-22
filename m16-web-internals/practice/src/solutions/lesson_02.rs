//! Эталонные решения задач урока 16.2. «Сервер на TCP вручную».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_02`.

use std::io::ErrorKind;

/// Разобранная голова сообщения (задача 3).
#[derive(Debug, PartialEq)]
pub struct Head {
    /// Метод.
    pub method: String,
    /// Цель.
    pub target: String,
    /// Версия.
    pub version: String,
    /// Заголовки в порядке появления, имена в нижнем регистре.
    pub headers: Vec<(String, String)>,
}

/// Почему голова не разобралась (задача 3).
#[derive(Debug, PartialEq)]
pub enum HeadError {
    /// Голова пустая.
    Empty,
    /// В первой строке меньше двух частей.
    TooFew,
    /// Строка заголовка без двоеточия; в ошибку идёт строка.
    BadHeader(String),
}

/// Что делать с ошибкой соединения (задача 5).
#[derive(Debug, PartialEq)]
pub enum Outcome {
    /// Клиент молчит дольше таймаута: `WouldBlock` или `TimedOut`.
    Timeout,
    /// Клиент ушёл: обрыв соединения любого вида.
    Gone,
    /// Наша ошибка.
    Ours,
}

/// Задача 1. Собирает полный текст ответа HTTP/1.1.
pub fn build_response(status: u16, reason: &str, body: &str) -> String {
    let mut reply = format!("HTTP/1.1 {status} {reason}\r\n");
    reply.push_str("Content-Type: text/plain; charset=utf-8\r\n");
    reply.push_str(&format!("Content-Length: {}\r\n", body.len()));
    reply.push_str("Connection: close\r\n\r\n");
    reply.push_str(body);
    reply
}

/// Задача 2. Подбирает код и текст для маршрутов урока.
pub fn route(method: &str, target: &str) -> (u16, &'static str) {
    match (method, target) {
        ("GET", "/") => (200, "это главная страница"),
        ("POST", "/echo") => (200, "эхо работает"),
        (_, "/echo") => (405, "echo понимает только POST"),
        _ => (404, "такого пути нет"),
    }
}

/// Задача 3. Разбирает голову сообщения.
pub fn parse_head(head: &str) -> Result<Head, HeadError> {
    let mut lines = head.lines();
    let first = lines.next().ok_or(HeadError::Empty)?;
    let mut parts = first.split(' ');
    let (Some(method), Some(target)) = (parts.next(), parts.next()) else {
        return Err(HeadError::TooFew);
    };
    let version = parts.next().unwrap_or("HTTP/1.1");
    let mut headers = Vec::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let Some((key, value)) = line.split_once(':') else {
            return Err(HeadError::BadHeader(String::from(line)));
        };
        headers.push((key.trim().to_ascii_lowercase(), value.trim().to_string()));
    }
    Ok(Head {
        method: String::from(method),
        target: String::from(target),
        version: String::from(version),
        headers,
    })
}

/// Задача 4. Подпись к коду состояния — для людей, не для программ.
pub fn status_text(code: u16) -> &'static str {
    match code {
        200 => "OK",
        204 => "No Content",
        301 => "Moved Permanently",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        413 => "Content Too Large",
        500 => "Internal Server Error",
        503 => "Service Unavailable",
        _ => "Unknown",
    }
}

/// Задача 5 со звёздочкой. Классифицирует ошибку соединения.
pub fn classify(error: &std::io::Error) -> Outcome {
    match error.kind() {
        ErrorKind::WouldBlock | ErrorKind::TimedOut => Outcome::Timeout,
        ErrorKind::ConnectionReset
        | ErrorKind::ConnectionAborted
        | ErrorKind::UnexpectedEof
        | ErrorKind::NotConnected
        | ErrorKind::BrokenPipe => Outcome::Gone,
        _ => Outcome::Ours,
    }
}

#[cfg(test)]
#[path = "../lesson_02_tests.rs"]
mod tests;
