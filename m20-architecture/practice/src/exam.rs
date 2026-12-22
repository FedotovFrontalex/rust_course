//! Практические задачи экзамена Модуля 20.
//!
//! Проверка из папки `practice`: `cargo test exam`.
//!
//! Newtype, Builder и состояния — без сети и зависимостей.
//! Эталонные решения: `cargo test --features solutions exam`.

/// Задача 1. Доменный тип — дан.
#[derive(Debug, PartialEq)]
pub struct UserId(pub u32);

/// Задача 1. Валидация на входе.
#[allow(unused_variables)]
pub fn user_id(id: u32) -> Result<UserId, &'static str> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 1. Доступ к значению.
#[allow(unused_variables)]
pub fn user_id_value(user: &UserId) -> u32 {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Сборка адреса.
#[allow(unused_variables)]
pub fn build_url(host: &str, port: Option<u16>, path: &str) -> String {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Состояния заказа — дано.
#[derive(Debug, PartialEq)]
pub enum OrderState {
    Draft,
    Paid,
    Shipped,
}

/// Задача 3. Переход состояния.
#[allow(unused_variables)]
pub fn advance(state: &OrderState) -> OrderState {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Ошибки сервиса — дано.
#[derive(Debug, PartialEq)]
pub enum AppError {
    NotFound { id: u64 },
    BadRequest,
    Internal,
}

/// Задача 4. HTTP-статус ошибки.
#[allow(unused_variables)]
pub fn http_status(error: &AppError) -> u16 {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
