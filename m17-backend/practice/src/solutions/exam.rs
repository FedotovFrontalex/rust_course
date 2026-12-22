//! Эталонные решения практических задач экзамена Модуля 17.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.

use std::collections::HashMap;
use std::sync::Mutex;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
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

/// Задача 1. Мост ошибок в ответы.
impl IntoResponse for NoteError {
    fn into_response(self) -> Response {
        let (status, text) = match self {
            Self::NotFound(id) => (StatusCode::NOT_FOUND, format!("заметки {id} нет")),
            Self::Empty => (StatusCode::BAD_REQUEST, String::from("текст пуст")),
        };
        (status, text).into_response()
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
        let notes = self.notes.lock().expect("мьютекс свободен");
        let mut sorted: Vec<Note> = notes.values().cloned().collect();
        sorted.sort_by_key(|note| note.id);
        sorted
    }

    fn create(&self, text: String) -> Result<Note, NoteError> {
        if text.trim().is_empty() {
            return Err(NoteError::Empty);
        }
        let mut next_id = self.next_id.lock().expect("мьютекс свободен");
        *next_id += 1;
        let id = *next_id;
        drop(next_id);

        let mut notes = self.notes.lock().expect("мьютекс свободен");
        let note = Note {
            id,
            text,
        };
        notes.insert(id, note.clone());
        Ok(note)
    }

    fn delete(&self, id: u32) -> Result<(), NoteError> {
        let mut notes = self.notes.lock().expect("мьютекс свободен");
        notes.remove(&id).ok_or(NoteError::NotFound(id))?;
        Ok(())
    }
}

/// Задача 3. Слой-функция: дописывает заголовок ответа.
pub async fn add_header(request: axum::extract::Request, next: axum::middleware::Next) -> Response {
    let mut response = next.run(request).await;
    response
        .headers_mut()
        .insert("x-served-by", "экзамен".parse().expect("ASCII"));
    response
}

/// Задача 4. Маршрутизатор CRUD заметок.
pub fn build_router<S: NoteStore + 'static>(store: std::sync::Arc<S>) -> axum::Router {
    async fn list<S: NoteStore>(
        State(store): State<std::sync::Arc<S>>,
    ) -> axum::Json<Vec<Note>> {
        axum::Json(store.list())
    }

    async fn show<S: NoteStore>(
        State(store): State<std::sync::Arc<S>>,
        Path(note_id): Path<u32>,
    ) -> Result<axum::Json<Note>, NoteError> {
        let notes = store.list();
        let note = notes
            .into_iter()
            .find(|note| note.id == note_id)
            .ok_or(NoteError::NotFound(note_id))?;
        Ok(axum::Json(note))
    }

    async fn create<S: NoteStore>(
        State(store): State<std::sync::Arc<S>>,
        axum::Json(new): axum::Json<serde_json::Value>,
    ) -> Result<(StatusCode, axum::Json<Note>), NoteError> {
        let text = new
            .get("text")
            .and_then(|value| value.as_str())
            .ok_or(NoteError::Empty)?;
        let note = store.create(String::from(text))?;
        Ok((StatusCode::CREATED, axum::Json(note)))
    }

    async fn remove<S: NoteStore>(
        State(store): State<std::sync::Arc<S>>,
        Path(note_id): Path<u32>,
    ) -> Result<StatusCode, NoteError> {
        store.delete(note_id)?;
        Ok(StatusCode::NO_CONTENT)
    }

    axum::Router::new()
        .route("/notes", get(list).post(create))
        .route("/notes/{note_id}", get(show).delete(remove))
        .with_state(store)
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
