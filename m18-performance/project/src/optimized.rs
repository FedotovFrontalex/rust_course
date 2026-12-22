//! Оптимизированный парсер: ёмкость заранее, байтовое сравнение.

use crate::model::{Entry, ParseError};

pub fn parse_optimized(text: &str) -> Result<Vec<Entry>, ParseError> {
    let mut entries = Vec::with_capacity(text.lines().count());
    for (index, line) in text.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') { continue; }
        let sep = line.find('=').ok_or(ParseError::MissingSeparator(index + 1))?;
        let key = line[..sep].trim();
        if key.is_empty() { return Err(ParseError::EmptyKey(index + 1)); }
        let value = line[sep + 1..].trim();
        entries.push(Entry {
            key: String::from(key),
            value: String::from(value),
        });
    }
    Ok(entries)
}
