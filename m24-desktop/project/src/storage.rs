//! Локальное хранилище: JSON-строки в файле (уроки 24.6 и 23.2).

use crate::store::NoteStore;
use std::fs;
use std::path::Path;

#[derive(Debug, PartialEq)]
pub enum StorageError {
    ReadFailed,
    WriteFailed,
    BadFormat,
}

/// Сериализация хранилища в JSON-строку (уроки 21.4 и 15.4-аналогия).
pub fn serialize(store: &NoteStore) -> String {
    let notes: Vec<String> = store
        .notes()
        .iter()
        .map(|note| format!("\"{note}\""))
        .collect();
    format!("[{}]", notes.join(", "))
}

/// Разбор JSON-строки: упрощённый парсер заметок без serde.
pub fn parse(text: &str) -> Result<NoteStore, StorageError> {
    let trimmed = text.trim();
    if !trimmed.starts_with('[') || !trimmed.ends_with(']') {
        return Err(StorageError::BadFormat);
    }
    let inner = &trimmed[1..trimmed.len() - 1];
    if inner.trim().is_empty() {
        return Ok(NoteStore::new());
    }
    let notes: Vec<String> = inner
        .split(",\n")
        .flat_map(|part| part.split(','))
        .map(|part| part.trim().trim_matches('"').to_string())
        .filter(|note| !note.is_empty())
        .collect();
    Ok(NoteStore::from_notes(notes))
}

/// Сохранение в файл.
pub fn save_notes(store: &NoteStore, path: &Path) -> Result<(), StorageError> {
    let text = serialize(store);
    fs::write(path, text).map_err(|_| StorageError::WriteFailed)
}

/// Загрузка из файла.
pub fn load_notes(path: &Path) -> Result<NoteStore, StorageError> {
    let text = fs::read_to_string(path).map_err(|_| StorageError::ReadFailed)?;
    parse(&text)
}

#[cfg(test)]
#[path = "../tests/storage_tests.rs"]
mod tests;
