//! Работа с текстом.

/// Задача 1.
pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

/// Задача 1.
pub fn is_question(text: &str) -> bool {
    text.trim().ends_with('?')
}

/// Задача 4.
pub fn initials(name: &str) -> String {
    let mut parts = Vec::new();
    for word in name.split_whitespace() {
        if let Some(first) = word.chars().next() {
            parts.push(format!("{first}."));
        }
    }
    parts.join(" ")
}
