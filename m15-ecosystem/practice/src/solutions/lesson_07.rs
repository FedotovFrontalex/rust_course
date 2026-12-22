//! Эталонные решения задач урока 15.7. «Кодогенерация и gRPC».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_07`.

use prost::Message;

/// Точка из схемы `message Point { int64 x = 1; int64 y = 2; }` (задача 1).
#[derive(Clone, PartialEq, prost::Message)]
pub struct Point {
    /// Координата по горизонтали.
    #[prost(int64, tag = "1")]
    pub x: i64,
    /// Координата по вертикали.
    #[prost(int64, tag = "2")]
    pub y: i64,
}

/// Что не так с рамкой сообщения gRPC (задача 2).
#[derive(Debug, PartialEq)]
pub enum FrameError {
    /// Рамка короче пяти байт — в ней нет даже заголовка.
    Short,
    /// Первый байт не ноль: сообщение сжато, а сжатие не включено.
    Compressed(u8),
    /// Заявленная длина не равна числу байт после заголовка.
    Length(usize),
}

/// Почему метод не смог выполнить запрос (задача 3).
#[derive(Debug)]
pub enum Failure {
    /// Название задачи пусто.
    BlankTitle,
    /// Задачи с таким номером нет.
    NotFound,
    /// Хранилище не отвечает.
    StorageDown,
    /// У запроса нет учётных данных.
    NotSignedIn,
}

/// Почему varint не читается (задачи 4 и 5).
#[derive(Debug, PartialEq)]
pub enum VarintError {
    /// Байтов не осталось, а число ещё не началось.
    Empty,
    /// Последний байт требует продолжения, а байтов больше нет.
    Truncated,
    /// Число занимает больше десяти байт — в `u64` столько не помещается.
    TooLong,
    /// Номер поля в ключе равен нулю, а нумерация начинается с единицы.
    ZeroField,
}

/// Задача 1. Кодирует точку в байты protobuf.
pub fn encode_point(x: i64, y: i64) -> Vec<u8> {
    Point { x, y }.encode_to_vec()
}

/// Задача 1. Читает точку из байтов protobuf.
pub fn decode_point(bytes: &[u8]) -> Result<Point, prost::DecodeError> {
    Point::decode(bytes)
}

/// Задача 2. Рамка сообщения gRPC: признак сжатия, длина и данные.
pub fn frame(payload: &[u8]) -> Vec<u8> {
    let mut frame = Vec::with_capacity(5 + payload.len());
    frame.push(0);
    frame.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    frame.extend_from_slice(payload);
    frame
}

/// Задача 2. Проверяет рамку и возвращает данные.
pub fn payload(frame: &[u8]) -> Result<&[u8], FrameError> {
    let [flag, a, b, c, d, rest @ ..] = frame else {
        return Err(FrameError::Short);
    };
    if *flag != 0 {
        return Err(FrameError::Compressed(*flag));
    }
    let length = u32::from_be_bytes([*a, *b, *c, *d]) as usize;
    if rest.len() == length {
        Ok(rest)
    } else {
        Err(FrameError::Length(length))
    }
}

/// Задача 3. Подбирает код состояния и текст для ошибки сервиса.
pub fn status_for(failure: Failure) -> tonic::Status {
    match failure {
        Failure::BlankTitle => tonic::Status::invalid_argument("название пусто"),
        Failure::NotFound => tonic::Status::not_found("задача не найдена"),
        Failure::StorageDown => tonic::Status::unavailable("хранилище недоступно"),
        Failure::NotSignedIn => tonic::Status::unauthenticated("нужен вход"),
    }
}

/// Задача 3. Говорит, повторять ли вызов после ошибки с таким кодом.
pub fn retryable(code: tonic::Code) -> bool {
    code == tonic::Code::Unavailable
}

/// Задача 4. Кодирует число в семибитные группы.
pub fn encode_varint(mut value: u64) -> Vec<u8> {
    let mut bytes = Vec::new();
    loop {
        let mut byte = (value & 0x7F) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        bytes.push(byte);
        if value == 0 {
            return bytes;
        }
    }
}

/// Задача 4. Читает число из начала байтов.
pub fn decode_varint(bytes: &[u8]) -> Result<u64, VarintError> {
    if bytes.is_empty() {
        return Err(VarintError::Empty);
    }
    let mut value = 0;
    for (index, &byte) in bytes.iter().enumerate() {
        if index == 10 {
            return Err(VarintError::TooLong);
        }
        value |= u64::from(byte & 0x7F) << (7 * index);
        if byte & 0x80 == 0 {
            return Ok(value);
        }
    }
    if bytes.len() >= 10 {
        Err(VarintError::TooLong)
    } else {
        Err(VarintError::Truncated)
    }
}

/// Задача 5 со звёздочкой. Кодирует ключ поля: номер и тип значения.
pub fn wire_key(field: u32, wire_type: u8) -> Vec<u8> {
    encode_varint(u64::from(field) << 3 | u64::from(wire_type))
}

/// Задача 5 со звёздочкой. Читает ключ поля: номер, тип значения и число байт.
pub fn read_key(bytes: &[u8]) -> Result<(u32, u8, usize), VarintError> {
    let key = decode_varint(bytes)?;
    let field = (key >> 3) as u32;
    if field == 0 {
        return Err(VarintError::ZeroField);
    }
    let used = bytes.iter().take_while(|&&byte| byte & 0x80 != 0).count() + 1;
    Ok((field, (key & 7) as u8, used))
}

#[cfg(test)]
#[path = "../lesson_07_tests.rs"]
mod tests;
