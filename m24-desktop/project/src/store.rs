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
