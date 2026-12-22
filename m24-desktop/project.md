# Проект модуля 24. «Заметки с локальным хранилищем»

**Модуль:** 24. Настольные приложения · **Проект**  
**Предыдущий урок:** [24.8. Сборка и распространение](08-build-distribution.md) · **Дальше:** [Экзамен по модулю 24](exam.md)

## Постановка

Приложение заметок с локальным хранилищем: логика (добавление, удаление, поиск) и хранилище (JSON-файл) — крейт `notes-app` без GUI; интерфейс — тонкий слой egui/iced поверх него (уроки 24.1–24.6). Вся логика тестируется на ПК.

```text
notes-app
|-- Cargo.toml
|-- src
|   |-- lib.rs        корень: модули и переэкспорты
|   |-- store.rs      логика: добавление, удаление, поиск (урок 24.1)
|   `-- storage.rs    локальное хранилище: JSON-файл (уроки 24.6 и 23.2)
`-- tests
    |-- store_tests.rs      тесты логики
    `-- storage_tests.rs    тесты хранилища
```

Главная идея проекта: **GUI — тонкий слой.** Логика и хранилище тестируются `cargo test`-ом без окон; интерфейс (egui/iced/Tauri) подключается сверху и вызывает методы (уроки 24.1, 24.2 и 17.8).

## Что понадобится

- Крейты: только стандартная библиотека (JSON — упрощённый парсер без serde).
- GUI-каркас — за рамками проекта: логика готова к подключению.

## Как работать

Создайте крейт `cargo new notes-app --lib`. Этапы: логика, хранилище, тесты.

## Этап 1. Манифест

**Файл `Cargo.toml`**

```toml
[package]
name = "notes-app"
version = "0.1.0"
edition = "2024"

[lints.clippy]
missing_errors_doc = "warn"
```

## Этап 2. Логика заметок

**Файл `src/store.rs`**

```rust
//! Логика заметок: добавление, удаление, поиск — без GUI (уроки 24.1 и 17.8).

/// Логика заметок: интерфейс — тонкий слой над ней.
#[derive(Debug, Default)]
pub struct NoteStore {
    notes: Vec<String>,
}

impl NoteStore {
    /// Пустое хранилище.
    pub fn new() -> Self {
        NoteStore { notes: Vec::new() }
    }

    /// Хранилище из списка заметок.
    pub fn from_notes(notes: Vec<String>) -> Self {
        NoteStore { notes }
    }

    /// Добавление непустой заметки: возвращает позицию.
    pub fn add(&mut self, text: &str) -> Option<usize> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        self.notes.push(String::from(text));
        Some(self.notes.len() - 1)
    }

    /// Удаление по позиции: `None`, если позиции нет.
    pub fn delete(&mut self, index: usize) -> Option<String> {
        if index >= self.notes.len() {
            return None;
        }
        Some(self.notes.remove(index))
    }

    /// Поиск подстроки без учёта регистра.
    pub fn search(&self, query: &str) -> Vec<usize> {
        let query = query.to_lowercase();
        self.notes
            .iter()
            .enumerate()
            .filter(|(index, note)| {
                let _ = index;
                note.to_lowercase().contains(&query)
            })
            .map(|(index, _)| index)
            .collect()
    }

    /// Все заметки для интерфейса.
    pub fn notes(&self) -> &[String] {
        &self.notes
    }

    /// Число заметок.
    pub fn len(&self) -> usize {
        self.notes.len()
    }

    /// Пусто ли хранилище.
    pub fn is_empty(&self) -> bool {
        self.notes.is_empty()
    }
}

#[cfg(test)]
#[path = "../tests/store_tests.rs"]
mod tests;
```

Добавление — только непустые; удаление — `None` на чужой позиции; поиск — без учёта регистра (уроки 24.1, 4.6 и 20.6).

## Этап 3. Локальное хранилище

**Файл `src/storage.rs`**

```rust,ignore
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
```

JSON-сериализация без serde: список строк; ошибки — `StorageError` с тремя вариантами (уроки 23.2 и 20.6).


## Этап 4. Корень

**Файл `src/lib.rs`**

```rust,ignore
//! Заметки: логика и локальное хранилище без GUI.

pub mod storage;
pub mod store;

pub use storage::{load_notes, save_notes, StorageError};
pub use store::NoteStore;
```

## Этап 5. Тесты

**Файл `tests/store_tests.rs`**

```rust,ignore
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
```

**Файл `tests/storage_tests.rs`**

```rust,ignore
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
```

Тест сохранения пишет во временный файл и убирает за собой (уроки 23.2 и 17.8).

## Этап 6. Прогон

```console
$ cargo test
running 10 tests
...
test result: ok. 10 passed
```

## Финальная проверка

```console
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo test
```

## Справочная реализация

Готовый проект — в папке `project/`.

## Документация

| О чём | Где почитать |
|---|---|
| Логика отдельно | [урок 24.1 «Обзор GUI в Rust»](01-overview.md) |
| Интеграция с ОС | [урок 24.6 «Интеграция с ОС»](06-os-integration.md) |
| Файлы | [урок 23.2 «Файлы и дескрипторы»](../m23-system/02-files-descriptors.md) |
| Пирамида тестов | [урок 17.8 «Тестирование сервиса»](../m17-backend/08-testing.md) |

## Задания для самостоятельного расширения

1. **egui-слой.** Подключите `eframe` и тонкий интерфейс над `NoteStore` (уроки 24.2 и 24.7).
2. **serde.** Замените ручной парсер на serde_json (уроки 15.4 и 24.8).
3. **Поиск с кешем.** Кешируйте поиск как в уроке 24.2 — пересчёт только при изменении.
