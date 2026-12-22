//! Эталонные решения практических задач экзамена Модуля 24.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.

/// Задача 1. Модель UI.
pub fn ui_model(kind: &str) -> &'static str {
    match kind {
        "immediate" => "egui",
        "retained" => "iced или Slint",
        _ => "модель не описана",
    }
}

/// Задача 2. Логика заметок.
pub fn add_valid(store: &mut Vec<String>, text: &str) -> bool {
    let text = text.trim();
    if text.is_empty() {
        return false;
    }
    store.push(String::from(text));
    true
}

/// Задача 3. Поиск.
pub fn search_indices(notes: &[String], query: &str) -> Vec<usize> {
    let query = query.to_lowercase();
    notes
        .iter()
        .enumerate()
        .filter(|(index, note)| {
            let _ = index;
            note.to_lowercase().contains(&query)
        })
        .map(|(index, _)| index)
        .collect()
}

/// Задача 4. Бюджет кадра.
pub fn frame_budget(operations_ms: &[f64], budget_ms: f64) -> f64 {
    let total: f64 = operations_ms.iter().sum();
    total.min(budget_ms)
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
