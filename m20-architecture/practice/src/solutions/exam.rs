//! Эталонные решения практических задач экзамена Модуля 20.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.

/// Задача 1. Доменный тип — дан.
#[derive(Debug, PartialEq)]
pub struct UserId(pub u32);

/// Задача 1. Валидация на входе.
pub fn user_id(id: u32) -> Result<UserId, &'static str> {
    if id == 0 {
        Err("идентификатор не может быть нулём")
    } else {
        Ok(UserId(id))
    }
}

/// Задача 1. Доступ к значению.
pub fn user_id_value(user: &UserId) -> u32 {
    user.0
}

/// Задача 2. Сборка адреса.
pub fn build_url(host: &str, port: Option<u16>, path: &str) -> String {
    match port {
        Some(port) => format!("{host}:{port}{path}"),
        None => format!("{host}{path}"),
    }
}

/// Задача 3. Состояния заказа — дано.
#[derive(Debug, PartialEq)]
pub enum OrderState {
    Draft,
    Paid,
    Shipped,
}

/// Задача 3. Переход состояния.
pub fn advance(state: &OrderState) -> OrderState {
    match state {
        OrderState::Draft => OrderState::Paid,
        OrderState::Paid => OrderState::Shipped,
        OrderState::Shipped => OrderState::Shipped,
    }
}

/// Задача 4. Ошибки сервиса — дано.
#[derive(Debug, PartialEq)]
pub enum AppError {
    NotFound { id: u64 },
    BadRequest,
    Internal,
}

/// Задача 4. HTTP-статус ошибки.
pub fn http_status(error: &AppError) -> u16 {
    match error {
        AppError::NotFound { .. } => 404,
        AppError::BadRequest => 400,
        AppError::Internal => 500,
    }
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
