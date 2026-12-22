//! Тесты локального хранилища.

use notes_app::{load_notes, parse, save_notes, NoteStore, StorageError};
use std::path::PathBuf;

fn temp_path() -> PathBuf {
    std::env::temp_dir().join("notes-app-test.json")
}

#[test]
fn serialize_and_parse_roundtrip() {
    let mut store = NoteStore::new();
    let _ = store.add("первая");
    let _ = store.add("вторая");
    let text = notes_app::serialize(&store);
    let parsed = parse(&text).expect("разбор");
    assert_eq!(parsed.notes(), store.notes());
}

#[test]
fn parse_accepts_empty_list() {
    let parsed = parse("[]").expect("разбор");
    assert!(parsed.is_empty());
}

#[test]
fn parse_rejects_bad_format() {
    assert_eq!(parse("не список"), Err(StorageError::BadFormat));
}

#[test]
fn save_and_load_roundtrip() {
    let mut store = NoteStore::new();
    let _ = store.add("сохранённая");
    let path = temp_path();
    save_notes(&store, &path).expect("сохранение");
    let loaded = load_notes(&path).expect("загрузка");
    assert_eq!(loaded.notes(), store.notes());
    let _ = std::fs::remove_file(path);
}

#[test]
fn load_missing_file_is_error() {
    let path = PathBuf::from("/нет/такого/файла.json");
    assert_eq!(load_notes(&path), Err(StorageError::ReadFailed));
}
