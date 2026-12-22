//! Исходный парсер: посимвольное чтение и String для каждого поля.

use crate::model::{Entry, ParseError};

pub fn parse_original(text: &str) -> Result<Vec<Entry>, ParseError> {
    let mut entries = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() || line.starts_with('#') { continue; }
        let (key, value) = line.split_once('=').ok_or(
            ParseError::MissingSeparator(index + 1))?;
        let key = key.trim().to_string();
        let value = value.trim().to_string();
        if key.is_empty() { return Err(ParseError::EmptyKey(index + 1)); }
        entries.push(Entry { key, value });
    }
    Ok(entries)
}
