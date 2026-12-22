//! Эталонные решения задач урока 10.2.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions --test lesson_02`.

use std::collections::BTreeMap;

/// Поиск документов по словам: для каждого слова — документы, где оно встречается.
#[derive(Debug, Default)]
pub struct Index {
    /// Слово в нижнем регистре и документы в порядке добавления.
    words: BTreeMap<String, Vec<String>>,
}

impl Index {
    /// Пустой индекс.
    pub fn new() -> Self {
        Index::default()
    }

    /// Задача 1. Повторное слово в одном тексте не дублирует документ.
    pub fn add(&mut self, document: &str, text: &str) {
        for word in text.split(' ').filter(|word| !word.is_empty()) {
            let documents = self.words.entry(word.to_lowercase()).or_default();
            if !documents.iter().any(|known| known.as_str() == document) {
                documents.push(String::from(document));
            }
        }
    }

    /// Задача 2. Запрос приводится к нижнему регистру — как и слова при добавлении.
    pub fn search(&self, word: &str) -> Vec<&str> {
        match self.words.get(word.to_lowercase().as_str()) {
            Some(documents) => documents.iter().map(String::as_str).collect(),
            None => Vec::new(),
        }
    }

    /// Задача 3. У таблицы ключ — слово, поэтому достаточно `len()`.
    pub fn word_count(&self) -> usize {
        self.words.len()
    }

    /// Задача 4.
    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    /// Задача 5 со звёздочкой. Таблица обходит слова по алфавиту,
    /// поэтому строгое сравнение оставляет первое из равных.
    pub fn most_common(&self) -> Option<&str> {
        let mut best: Option<(&str, usize)> = None;
        for (word, documents) in &self.words {
            if best.is_none_or(|(_, count)| documents.len() > count) {
                best = Some((word.as_str(), documents.len()));
            }
        }
        best.map(|(word, _)| word)
    }
}
