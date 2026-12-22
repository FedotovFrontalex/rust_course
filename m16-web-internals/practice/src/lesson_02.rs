//! Задачи урока 16.2. «Сервер на TCP вручную».
//!
//! Проверка из папки `practice`: `cargo test lesson_02`.
//!
//! Сборка ответа и разбор запроса стандартной библиотекой, подписи к кодам
//! состояния и классификация ошибок соединения. Задача 5 — со звёздочкой.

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
#[allow(unused_variables)]
pub fn build_response(status: u16, reason: &str, body: &str) -> String {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Подбирает код и текст для маршрутов урока.
#[allow(unused_variables)]
pub fn route(method: &str, target: &str) -> (u16, &'static str) {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Разбирает голову сообщения.
#[allow(unused_variables)]
pub fn parse_head(head: &str) -> Result<Head, HeadError> {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Подпись к коду состояния — для людей, не для программ.
#[allow(unused_variables)]
pub fn status_text(code: u16) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Классифицирует ошибку соединения.
#[allow(unused_variables)]
pub fn classify(error: &std::io::Error) -> Outcome {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_02_tests.rs"]
mod tests;
