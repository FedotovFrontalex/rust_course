//! Типизированные ошибки и их HTTP-статусы (уроки 20.6 и 17.2).

#[derive(Debug, PartialEq)]
pub enum ServiceError {
    NotFound { id: u64 },
    BadRequest { reason: String },
    Internal,
}

impl ServiceError {
    /// Текст для пользователя — то, что дал бы `#[error("..")]`.
    pub fn display(&self) -> String {
        match self {
            ServiceError::NotFound { id } => format!("задача {id} не найдена"),
            ServiceError::BadRequest { reason } => format!("плохой запрос: {reason}"),
            ServiceError::Internal => String::from("внутренняя ошибка"),
        }
    }

    /// HTTP-статус — мост `IntoResponse` из урока 17.2.
    pub fn http_status(&self) -> u16 {
        match self {
            ServiceError::NotFound { .. } => 404,
            ServiceError::BadRequest { .. } => 400,
            ServiceError::Internal => 500,
        }
    }
}
