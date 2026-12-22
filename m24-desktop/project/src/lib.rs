//! Заметки: логика и локальное хранилище без GUI.

pub mod storage;
pub mod store;

pub use storage::{load_notes, save_notes, StorageError};
pub use store::NoteStore;
