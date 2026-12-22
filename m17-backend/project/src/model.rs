//! Модель данных задачи: в памяти, без базы.

use serde::{Deserialize, Serialize};

/// Задача из списка.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Task {
    /// Номер задачи.
    pub id: u32,
    /// Заголовок.
    pub title: String,
    /// Выполнена ли.
    pub done: bool,
}

/// Данные для создания задачи.
#[derive(Debug, Deserialize)]
pub struct NewTask {
    /// Заголовок.
    pub title: String,
}

/// Сбой сервиса: предметные ошибки без HTTP.
#[derive(Debug, PartialEq)]
pub enum TaskError {
    /// Задачи с таким номером нет.
    NotFound(u32),
    /// Заголовок пуст или состоит из пробелов.
    Empty,
}

impl axum::response::IntoResponse for TaskError {
    fn into_response(self) -> axum::response::Response {
        use axum::http::StatusCode;
        let (status, text) = match self {
            Self::NotFound(id) => (StatusCode::NOT_FOUND, format!("задачи {id} нет")),
            Self::Empty => (StatusCode::BAD_REQUEST, String::from("заголовок пуст")),
        };
        (status, text).into_response()
    }
}
