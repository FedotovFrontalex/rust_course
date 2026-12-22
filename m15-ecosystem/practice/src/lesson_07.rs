//! Задачи урока 15.7. «Кодогенерация и gRPC».
//!
//! Проверка из папки `practice`: `cargo test lesson_07`.
//!
//! Схема, `protoc` и сеть не нужны: разбор формата protobuf, рамка сообщения
//! gRPC и коды состояния проверяются на байтах и на типах `tonic::Status`.
//! Задача 5 — со звёздочкой.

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
#[allow(unused_variables)]
pub fn encode_point(x: i64, y: i64) -> Vec<u8> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 1. Читает точку из байтов protobuf.
#[allow(unused_variables)]
pub fn decode_point(bytes: &[u8]) -> Result<Point, prost::DecodeError> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Рамка сообщения gRPC: признак сжатия, длина и данные.
#[allow(unused_variables)]
pub fn frame(payload: &[u8]) -> Vec<u8> {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 2. Проверяет рамку и возвращает данные.
#[allow(unused_variables)]
pub fn payload(frame: &[u8]) -> Result<&[u8], FrameError> {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Подбирает код состояния и текст для ошибки сервиса.
#[allow(unused_variables)]
pub fn status_for(failure: Failure) -> tonic::Status {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 3. Говорит, повторять ли вызов после ошибки с таким кодом.
#[allow(unused_variables)]
pub fn retryable(code: tonic::Code) -> bool {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Кодирует число в семибитные группы.
#[allow(unused_variables)]
pub fn encode_varint(value: u64) -> Vec<u8> {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 4. Читает число из начала байтов.
#[allow(unused_variables)]
pub fn decode_varint(bytes: &[u8]) -> Result<u64, VarintError> {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Кодирует ключ поля: номер и тип значения.
#[allow(unused_variables)]
pub fn wire_key(field: u32, wire_type: u8) -> Vec<u8> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

/// Задача 5 со звёздочкой. Читает ключ поля: номер, тип значения и число байт.
#[allow(unused_variables)]
pub fn read_key(bytes: &[u8]) -> Result<(u32, u8, usize), VarintError> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_07_tests.rs"]
mod tests;
