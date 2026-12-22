//! Эталонные решения задач урока 24.2. «egui».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_02`.

/// Задача 1. Виджеты egui.
pub fn widget_role(widget: &str) -> &'static str {
    match widget {
        "button" => "кнопка с флагом clicked",
        "label" => "статический текст",
        "text_edit" => "поле ввода над &mut String",
        "checkbox" => "флажок над &mut bool",
        _ => "виджет не описан",
    }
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
pub fn add_two(notes: &mut Notes, first: &str, second: &str) -> usize {
    notes.set_draft(first);
    notes.add_draft();
    notes.set_draft(second);
    notes.add_draft();
    notes.notes().len()
}

/// Задача 3. Валидация пустой заметки.
pub fn draft_valid(draft: &str) -> bool {
    !draft.trim().is_empty()
}

/// Задача 4. Кадры в секунду.
pub fn frames_per_second(frame_ms: f64) -> f64 {
    if frame_ms <= 0.0 {
        return 0.0;
    }
    (1000.0 / frame_ms * 10.0).round() / 10.0
}

/// Задача 5 со звёздочкой. Кеш вычисления.
pub fn cached_count(text: &str, cache: &mut Option<(String, usize)>) -> usize {
    if let Some((cached_text, count)) = cache {
        if cached_text == text {
            return *count;
        }
    }
    let count = text.split_whitespace().count();
    *cache = Some((String::from(text), count));
    count
}

#[cfg(test)]
#[path = "../lesson_02_tests.rs"]
mod tests;
