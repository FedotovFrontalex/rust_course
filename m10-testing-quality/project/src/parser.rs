//! Разбор текста настроек: построчный проход с проверками.

use std::collections::BTreeMap;

use crate::error::{LookupError, ParseError, ParseKind};
use crate::value::Value;
use crate::Settings;

/// Годится ли строка как имя секции или ключа: не пуста и состоит из букв,
/// цифр, `_` и `-`.
pub(crate) fn is_valid_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|character| character.is_alphanumeric() || character == '_' || character == '-')
}

/// Делит полное имя на секцию и ключ. У корневых параметров секция пуста.
pub(crate) fn split_key(key: &str) -> Result<(&str, &str), LookupError> {
    let (section, name) = key.split_once('.').unwrap_or(("", key));
    let valid = is_valid_name(name) && (section.is_empty() || is_valid_name(section));
    if valid {
        Ok((section, name))
    } else {
        Err(LookupError::invalid_key(key))
    }
}

/// Разбирает текст в настройки. Первая ошибка останавливает разбор.
pub(crate) fn parse(text: &str) -> Result<Settings, ParseError> {
    let mut settings = Settings::default();
    let mut section = String::new();
    for (index, raw) in text.lines().enumerate() {
        let number = index + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            let name = parse_header(line)
                .map_err(|kind| ParseError::new(number, kind))?;
            if settings.sections.contains_key(&name) {
                let kind = ParseKind::DuplicateSection { name: name.clone() };
                return Err(ParseError::new(number, kind));
            }
            settings.sections.insert(name.clone(), BTreeMap::new());
            section = name;
        } else {
            let (key, value) = parse_entry(line, number)?;
            let entries = settings.sections.entry(section.clone()).or_default();
            if entries.insert(key.clone(), value).is_some() {
                return Err(ParseError::new(number, ParseKind::DuplicateKey { key }));
            }
        }
    }
    Ok(settings)
}

/// Выделяет имя секции из строки вида `[server]`.
fn parse_header(line: &str) -> Result<String, ParseKind> {
    if !line.ends_with(']') {
        return Err(ParseKind::BadSectionHeader);
    }
    let name = line[1..line.len() - 1].trim();
    if is_valid_name(name) {
        Ok(String::from(name))
    } else {
        Err(ParseKind::BadSectionHeader)
    }
}

/// Разбирает строку «ключ = значение».
fn parse_entry(line: &str, number: usize) -> Result<(String, Value), ParseError> {
    let (name, text) = match line.split_once('=') {
        Some((name, text)) => (name.trim(), text.trim()),
        None => return Err(ParseError::new(number, ParseKind::MissingEquals)),
    };
    if !is_valid_name(name) {
        return Err(ParseError::new(number, ParseKind::BadKey));
    }
    let value = parse_value(text, number)?;
    Ok((String::from(name), value))
}

/// Определяет тип значения по его записи.
fn parse_value(text: &str, number: usize) -> Result<Value, ParseError> {
    if text.starts_with('"') {
        if text.len() >= 2 && text.ends_with('"') {
            return Ok(Value::Text(String::from(&text[1..text.len() - 1])));
        }
        return Err(ParseError::new(number, ParseKind::UnclosedQuote));
    }
    match text {
        "true" => Ok(Value::Flag(true)),
        "false" => Ok(Value::Flag(false)),
        _ if looks_like_number(text) => text
            .parse::<i64>()
            .map(Value::Number)
            .map_err(|_| ParseError::new(number, ParseKind::BadNumber)),
        _ => Ok(Value::Text(String::from(text))),
    }
}

/// Похож ли текст на целое число: необязательный минус и только цифры.
fn looks_like_number(text: &str) -> bool {
    let digits = if text.starts_with('-') { &text[1..] } else { text };
    !digits.is_empty() && digits.chars().all(|character| character.is_ascii_digit())
}
