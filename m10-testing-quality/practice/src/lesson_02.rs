//! Задачи урока 10.2. Интеграционные тесты.
//!
//! Проверка из папки `practice`: `cargo test --test lesson_02`.
//! Тесты лежат в файле `tests/lesson_02.rs` и подключают этот модуль
//! как посторонний крейт.

use std::collections::BTreeMap;

/// Поиск документов по словам: для каждого слова — документы, где оно встречается.
#[derive(Debug, Default)]
pub struct Index {
    /// Слово в нижнем регистре и документы в порядке добавления.
    #[allow(dead_code)]
    words: BTreeMap<String, Vec<String>>,
}

impl Index {
    /// Пустой индекс.
    pub fn new() -> Self {
        Index::default()
    }

    /// Задача 1. Добавляет документ: каждое слово текста в нижнем регистре
    /// получает имя документа, если его там ещё нет.
    ///
    /// Пример: `add("отчёт", "итог год итог")` даёт два слова.
    #[allow(unused_variables, unused_mut)]
    pub fn add(&mut self, document: &str, text: &str) {
        // TODO: решите задачу 1
        todo!()
    }

    /// Задача 2. Документы со словом в порядке добавления; регистр запроса
    /// не важен.
    ///
    /// Пример: для текстов «Кот спит на диване» и «Пёс лает на кота»
    /// запрос `"НА"` даёт оба документа.
    #[allow(unused_variables)]
    pub fn search(&self, word: &str) -> Vec<&str> {
        // TODO: решите задачу 2
        todo!()
    }

    /// Задача 3. Число разных слов в индексе.
    #[allow(unused_variables)]
    pub fn word_count(&self) -> usize {
        // TODO: решите задачу 3
        todo!()
    }

    /// Задача 4. `true`, если в индексе нет ни одного слова.
    #[allow(unused_variables)]
    pub fn is_empty(&self) -> bool {
        // TODO: решите задачу 4
        todo!()
    }

    /// Задача 5 со звёздочкой. Слово из наибольшего числа документов;
    /// при равенстве — первое по алфавиту. Пустой индекс даёт `None`.
    ///
    /// Пример: тексты «итог год итог» и «год план» дают `Some("год")`.
    #[allow(unused_variables)]
    pub fn most_common(&self) -> Option<&str> {
        // TODO: решите задачу 5
        todo!()
    }
}
