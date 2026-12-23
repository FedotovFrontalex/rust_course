//! Практические задачи экзамена Модуля 17.
//!
//! Проверка из папки `practice`: `cargo test exam`.
//!
//! Типаж хранилища, обработчик CRUD и слой — без сети.
//! Эталонные решения: `cargo test --features solutions exam`.

use std::collections::HashMap;
use std::sync::Mutex;

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};

/// Задача из списка.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Note {
    /// Номер.
    pub id: u32,
    /// Текст.
    pub text: String,
}

/// Ошибка сервиса заметок.
#[derive(Debug, PartialEq)]
pub enum NoteError {
    /// Заметки с таким номером нет.
    NotFound(u32),
    /// Текст пуст.
    Empty,
}

/// Мост ошибок в ответы (задача 1).
impl IntoResponse for NoteError {
    fn into_response(self) -> Response {
        // TODO: решите задачу 1
        todo!("решите задачу 1")
    }
}

/// Граница хранилища заметок (задача 2).
pub trait NoteStore: Send + Sync {
    /// Возвращает все заметки.
    fn list(&self) -> Vec<Note>;
    /// Создаёт заметку; пустая — ошибка.
    fn create(&self, text: String) -> Result<Note, NoteError>;
    /// Удаляет заметку.
    fn delete(&self, id: u32) -> Result<(), NoteError>;
}

/// Задача 2. Хранилище заметок в памяти.
#[derive(Debug, Default)]
pub struct MemoryNotes {
    /// Заметки по номерам.
    pub notes: Mutex<HashMap<u32, Note>>,
    /// Последний выданный номер.
    pub next_id: Mutex<u32>,
}

impl NoteStore for MemoryNotes {
    fn list(&self) -> Vec<Note> {
        // TODO: решите задачу 2
        todo!("решите задачу 2")
    }

    fn create(&self, _text: String) -> Result<Note, NoteError> {
        // TODO: решите задачу 2
        todo!("решите задачу 2")
    }

    fn delete(&self, _id: u32) -> Result<(), NoteError> {
        // TODO: решите задачу 2
        todo!("решите задачу 2")
    }
}

/// Задача 3. Слой-функция: дописывает заголовок ответа.
#[allow(unused_variables)]
pub async fn add_header(request: axum::extract::Request, next: axum::middleware::Next) -> Response {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Маршрутизатор CRUD заметок.
#[allow(unused_variables)]
pub fn build_router<S: NoteStore + 'static>(store: std::sync::Arc<S>) -> axum::Router {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
