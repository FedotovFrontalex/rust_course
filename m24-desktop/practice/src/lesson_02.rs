//! Задачи урока 24.2. «egui».
//!
//! Проверка из папки `practice`: `cargo test lesson_02`.
//!
//! Логика заметок и кеш — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Виджеты egui.
#[allow(unused_variables)]
pub fn widget_role(widget: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Логика заметок — дано.
#[derive(Debug, Default)]
pub struct Notes {
    draft: String,
    notes: Vec<String>,
}

impl Notes {
    /// Новое состояние заметок.
    pub fn new() -> Self {
        Notes {
            draft: String::new(),
            notes: Vec::new(),
        }
    }

    /// Ввод текста: поле редактирования.
    pub fn set_draft(&mut self, text: &str) {
        self.draft = String::from(text);
    }

    /// Добавление: только непустые заметки.
    pub fn add_draft(&mut self) -> bool {
        let draft = self.draft.trim().to_string();
        if draft.is_empty() {
            return false;
        }
        self.notes.push(draft);
        self.draft.clear();
        true
    }

    /// Снимок заметок для интерфейса.
    pub fn notes(&self) -> &[String] {
        &self.notes
    }
}

/// Задача 2. Добавление двух заметок.
#[allow(unused_variables)]
pub fn add_two(notes: &mut Notes, first: &str, second: &str) -> usize {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Валидация пустой заметки.
#[allow(unused_variables)]
pub fn draft_valid(draft: &str) -> bool {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Кадры в секунду.
#[allow(unused_variables)]
pub fn frames_per_second(frame_ms: f64) -> f64 {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Кеш вычисления.
#[allow(unused_variables)]
pub fn cached_count(text: &str, cache: &mut Option<(String, usize)>) -> usize {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_02_tests.rs"]
mod tests;
