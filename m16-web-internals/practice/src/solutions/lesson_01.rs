//! Эталонные решения задач урока 16.1. «HTTP изнутри».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_01`.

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
pub fn parse_request_line(line: &str) -> Result<(&str, &str, &str), LineError> {
    let parts: Vec<&str> = line.split(' ').collect();
    let problem = match parts.len() {
        0..=2 => LineError::TooFewParts,
        _ => LineError::TooManyParts,
    };
    let [method, target, version]: [&str; 3] = parts.try_into().map_err(|_| problem)?;
    if version.starts_with("HTTP/1.") {
        Ok((method, target, version))
    } else {
        Err(LineError::BadVersion(String::from(version)))
    }
}

/// Задача 2. Находит заголовок без учёта регистра.
pub fn header_value(head: &str, name: &str) -> Option<String> {
    let wanted = name.to_ascii_lowercase();
    head.lines().skip(1).find_map(|line| {
        let (key, value) = line.split_once(':')?;
        key.trim()
            .eq_ignore_ascii_case(&wanted)
            .then(|| value.trim().to_string())
    })
}

/// Задача 3. Длина тела по заголовку `Content-Length`.
pub fn content_length(head: &str) -> Result<Option<usize>, LengthError> {
    let mut numbers = Vec::new();
    for line in head.lines().skip(1) {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        if !key.trim().eq_ignore_ascii_case("content-length") {
            continue;
        }
        let value = value.trim();
        match value.parse::<usize>() {
            Ok(number) => numbers.push(number),
            Err(_) => return Err(LengthError::NotNumber(String::from(value))),
        }
    }
    let Some(first) = numbers.first() else {
        return Ok(None);
    };
    if numbers.iter().all(|number| number == first) {
        Ok(Some(*first))
    } else {
        Err(LengthError::Conflict)
    }
}

/// Задача 3. Говорит, запрещено ли тело у кода состояния.
pub fn cannot_have_body(status: u16) -> bool {
    (100..200).contains(&status) || status == 204 || status == 304
}

/// Задача 4. Собирает тело, переданное кусками.
pub fn decode_chunked(input: &str) -> Result<String, ChunkError> {
    let mut body = String::new();
    let mut rest = input;
    loop {
        let Some((size_line, remainder)) = rest.split_once("\r\n") else {
            return Err(ChunkError::NoSize);
        };
        let size = usize::from_str_radix(size_line, 16)
            .map_err(|_| ChunkError::BadSize(String::from(size_line)))?;
        if size == 0 {
            return Ok(body);
        }
        let (data, tail) = remainder
            .split_at_checked(size)
            .ok_or(ChunkError::Truncated)?;
        let tail = tail
            .strip_prefix("\r\n")
            .ok_or(ChunkError::NoSeparator)?;
        body.push_str(data);
        rest = tail;
    }
}

/// Задача 5 со звёздочкой. Достаёт первое полное сообщение из буфера.
pub fn next_message(buffer: &str) -> Result<(&str, &str), FrameError> {
    let Some((head, _)) = buffer.split_once("\r\n\r\n") else {
        return Err(FrameError::Incomplete);
    };
    let length = content_length(head).map_err(|_| FrameError::BadLength)?;
    let total = head.len() + 4 + length.unwrap_or(0);
    if buffer.len() < total {
        return Err(FrameError::Short);
    }
    Ok((&buffer[..total], &buffer[total..]))
}

#[cfg(test)]
#[path = "../lesson_01_tests.rs"]
mod tests;
