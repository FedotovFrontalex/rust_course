//! Тесты логики заметок.

use notes_app::NoteStore;

#[test]
fn add_adds_nonempty_note() {
    let mut store = NoteStore::new();
    assert_eq!(store.add("первая"), Some(0));
    assert_eq!(store.len(), 1);
}

#[test]
fn add_rejects_blank() {
    let mut store = NoteStore::new();
    assert_eq!(store.add("   "), None);
    assert!(store.is_empty());
}

#[test]
fn delete_removes_by_position() {
    let mut store = NoteStore::new();
    let _ = store.add("первая");
    let _ = store.add("вторая");
    assert_eq!(store.delete(0), Some(String::from("первая")));
    assert_eq!(store.delete(5), None);
    assert_eq!(store.len(), 1);
}

#[test]
fn search_is_case_insensitive() {
    let mut store = NoteStore::new();
    let _ = store.add("Первая заметка");
    let _ = store.add("Вторая");
    assert_eq!(store.search("замет"), vec![0]);
    assert_eq!(store.search("вторая"), vec![1]);
    assert!(store.search("нет").is_empty());
}
