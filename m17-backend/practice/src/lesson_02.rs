//! Задачи урока 17.2. «Архитектура приложения».
//!
//! Проверка из папки `practice`: `cargo test lesson_02`.
//!
//! Слои без сети: хранилище-типаж, сервис с правилами, ошибка как ответ.
//! Задача 5 — со звёздочкой.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;

use axum::extract::{Path, State};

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
    fn add(&self, _text: String) -> Result<u32, StorageError> {
        // TODO: решите задачу 1
        todo!("решите задачу 1")
    }

    fn get(&self, _id: u32) -> Result<Option<String>, StorageError> {
        // TODO: решите задачу 1
        todo!("решите задачу 1")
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
impl axum::response::IntoResponse for NoteError {
    fn into_response(self) -> axum::response::Response {
        // TODO: решите задачу 3
        todo!("решите задачу 3")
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
    #[allow(unused_variables)]
    pub fn create(&self, text: String) -> Result<u32, NoteError> {
        // TODO: решите задачу 2
        todo!("решите задачу 2")
    }

    /// Читает заметку; нет такой — ошибка.
    #[allow(unused_variables)]
    pub fn get(&self, id: u32) -> Result<String, NoteError> {
        // TODO: решите задачу 2
        todo!("решите задачу 2")
    }
}

/// Задача 4. Обработчик: заметка по номеру.
#[allow(unused_variables)]
pub async fn show(
    State(service): State<Arc<NoteService<MemoryNotes>>>,
    Path(note_id): Path<u32>,
) -> Result<String, NoteError> {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Хранилище, которое всегда отказывает.
#[derive(Debug, Default)]
pub struct BrokenStore;

impl NoteStore for BrokenStore {
    fn add(&self, _text: String) -> Result<u32, StorageError> {
        // TODO: решите задачу 5
        todo!("решите задачу 5")
    }

    fn get(&self, _id: u32) -> Result<Option<String>, StorageError> {
        // TODO: решите задачу 5
        todo!("решите задачу 5")
    }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_02_tests.rs"]
mod tests;
