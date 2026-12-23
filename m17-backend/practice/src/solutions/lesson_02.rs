//! Эталонные решения задач урока 17.2. «Архитектура приложения».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_02`.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

/// Сбой хранилища (задача 5).
#[derive(Debug, PartialEq)]
pub enum StorageError {
    /// Хранилище не отвечает.
    Down,
}

/// Граница хранилища: ни слова про HTTP (задача 1).
pub trait NoteStore: Send + Sync {
    /// Сохраняет заметку и возвращает её номер.
    fn add(&self, text: String) -> Result<u32, StorageError>;
    /// Читает заметку по номеру.
    fn get(&self, id: u32) -> Result<Option<String>, StorageError>;
}

/// Задача 1. Хранилище заметок в памяти.
#[derive(Debug, Default)]
pub struct MemoryNotes {
    /// Заметки по номерам.
    pub notes: Mutex<HashMap<u32, String>>,
    /// Последний выданный номер.
    pub next_id: Mutex<u32>,
}

impl NoteStore for MemoryNotes {
    fn add(&self, text: String) -> Result<u32, StorageError> {
        let mut next_id = self.next_id.lock().expect("мьютекс свободен");
        *next_id += 1;
        let id = *next_id;
        drop(next_id);

        let mut notes = self.notes.lock().expect("мьютекс свободен");
        notes.insert(id, text);
        Ok(id)
    }

    fn get(&self, id: u32) -> Result<Option<String>, StorageError> {
        let notes = self.notes.lock().expect("мьютекс свободен");
        Ok(notes.get(&id).cloned())
    }
}

/// Язык сервиса: предметные ошибки без HTTP-кодов (задача 2).
#[derive(Debug, PartialEq)]
pub enum NoteError {
    /// Заметка пуста.
    Empty,
    /// Заметки с таким номером нет.
    NotFound(u32),
    /// Хранилище отказало.
    Storage(StorageError),
}

/// Задача 3. Мост ошибок сервиса в коды состояния.
impl IntoResponse for NoteError {
    fn into_response(self) -> Response {
        let (status, text) = match self {
            NoteError::Empty => (StatusCode::BAD_REQUEST, String::from("заметка пуста")),
            NoteError::NotFound(id) => {
                (StatusCode::NOT_FOUND, format!("заметки {id} нет"))
            }
            NoteError::Storage(error) => {
                println!("сбой хранилища: {error:?}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    String::from("сбой хранилища"),
                )
            }
        };
        (status, text).into_response()
    }
}

/// Задача 2. Сервис с правилами над любым хранилищем.
#[derive(Debug)]
pub struct NoteService<S: NoteStore> {
    /// Хранилище, внедрённое через типаж.
    pub store: S,
}

impl<S: NoteStore> NoteService<S> {
    /// Создаёт сервис над хранилищем.
    pub fn new(store: S) -> Self {
        NoteService { store }
    }

    /// Создаёт заметку; пустая — ошибка.
    pub fn create(&self, text: String) -> Result<u32, NoteError> {
        if text.trim().is_empty() {
            return Err(NoteError::Empty);
        }
        self.store.add(text).map_err(NoteError::Storage)
    }

    /// Читает заметку; нет такой — ошибка.
    pub fn get(&self, id: u32) -> Result<String, NoteError> {
        match self.store.get(id).map_err(NoteError::Storage)? {
            Some(text) => Ok(text),
            None => Err(NoteError::NotFound(id)),
        }
    }
}

/// Задача 4. Обработчик: заметка по номеру.
pub async fn show(
    State(service): State<Arc<NoteService<MemoryNotes>>>,
    Path(note_id): Path<u32>,
) -> Result<String, NoteError> {
    service.get(note_id)
}

/// Задача 5 со звёздочкой. Хранилище, которое всегда отказывает.
#[derive(Debug, Default)]
pub struct BrokenStore;

impl NoteStore for BrokenStore {
    fn add(&self, _text: String) -> Result<u32, StorageError> {
        Err(StorageError::Down)
    }

    fn get(&self, _id: u32) -> Result<Option<String>, StorageError> {
        Err(StorageError::Down)
    }
}

#[cfg(test)]
#[path = "../lesson_02_tests.rs"]
mod tests;
